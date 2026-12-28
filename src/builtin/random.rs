//! entropy-seeded xoshiro256++ and a deterministic SplitMix64 stream for seeded calls
use std::cell::RefCell;
use std::sync::atomic::{AtomicU64, Ordering as AtomicOrdering};
use std::time::{SystemTime, UNIX_EPOCH};
use crate::value::*;
use crate::runtime::{Runtime, ExecResult};
use super::helpers::{arity, want_float, want_int, NativeEntry};

pub(super) const FUNCTIONS: &[NativeEntry] = &[("random", builtin_random)];


/// xoshiro256++ state
struct Rng {
    s: [u64; 4],
}

struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    fn new(seed: u64) -> Self {
        SplitMix64 { state: seed }
    }

    #[inline]
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

impl Rng {
    fn from_seed(seed: u64) -> Rng {
        let mut sm = SplitMix64::new(seed);
        let mut s = [sm.next(), sm.next(), sm.next(), sm.next()];
        if s == [0, 0, 0, 0] {
            s[0] = 0x9E37_79B9_7F4A_7C15;
        }
        Rng { s }
    }

    #[inline]
    fn next_u64(&mut self) -> u64 {
        let result = self.s[0]
            .wrapping_add(self.s[3])
            .rotate_left(23)
            .wrapping_add(self.s[0]);
        let t = self.s[1] << 17;
        self.s[2] ^= self.s[0];
        self.s[3] ^= self.s[1];
        self.s[1] ^= self.s[2];
        self.s[0] ^= self.s[3];
        self.s[2] ^= t;
        self.s[3] = self.s[3].rotate_left(45);
        result
    }

    #[inline]
    fn below(&mut self, bound: u64) -> u64 {
        if bound == 0 {
            return self.next_u64();
        }
        let mut x = self.next_u64();
        let mut m = (x as u128) * (bound as u128);
        let mut low = m as u64;
        if low < bound {
            let threshold = bound.wrapping_neg() % bound;
            while low < threshold {
                x = self.next_u64();
                m = (x as u128) * (bound as u128);
                low = m as u64;
            }
        }
        (m >> 64) as u64
    }

    #[inline]
    fn unit_f64(&mut self) -> f64 {
        // 53 random bits give a uniform double in [0, 1]
        ((self.next_u64() >> 11) as f64) * (1.0 / 9_007_199_254_740_992.0)
    }
}

fn entropy_seed() -> u64 {
    #[cfg(unix)]
    {
        use std::io::Read;
        if let Ok(mut f) = std::fs::File::open("/dev/urandom") {
            let mut buf = [0u8; 8];
            if f.read_exact(&mut buf).is_ok() {
                let v = u64::from_ne_bytes(buf);
                if v != 0 {
                    return v;
                }
            }
        }
    }
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    let count = COUNTER.fetch_add(1, AtomicOrdering::Relaxed);
    let pid = std::process::id() as u64;
    let mut sm = SplitMix64::new(nanos ^ count.rotate_left(17) ^ (pid << 32));
    sm.next() ^ pid
}

thread_local! {
    static RNG: RefCell<Rng> = RefCell::new(Rng::from_seed(entropy_seed()));
}

fn next_entropy_u64() -> u64 {
    RNG.with(|rng| rng.borrow_mut().next_u64())
}

fn hash_seed(v: &Value) -> Result<u64, String> {
    fn fnv1a(bytes: &[u8]) -> u64 {
        let mut hash: u64 = 0xCBF2_9CE4_8422_2325;
        for &b in bytes {
            hash ^= b as u64;
            hash = hash.wrapping_mul(0x0000_0100_0000_01B3);
        }
        let mut sm = SplitMix64::new(hash);
        sm.next()
    }
    match v {
        Value::Str(s) => Ok(fnv1a(s.as_bytes())),
        Value::Int(i) => Ok(fnv1a(&i.to_le_bytes())),
        Value::Bool(b) => Ok(fnv1a(&[*b as u8])),
        Value::Float(f) => Ok(fnv1a(&f.to_bits().to_le_bytes())),
        Value::Big(b) => {
            let text = b.to_string();
            Ok(fnv1a(text.as_bytes()))
        }
        Value::Null => Ok(fnv1a(b"null")),
        other => Err(format!(
            "random() seed must be str, int, float, bool, bigint or null, got '{}'",
            other.type_name()
        )),
    }
}

fn parse_mode(rt: &Runtime, v: &Value) -> ExecResult<bool> {
    let mode = match v {
        Value::Str(s) => &**s,
        other => {
            return Err(rt.fail(format!(
                "random() mode must be 'int' or 'float', got '{}'",
                other.type_name()
            )))
        }
    };
    match mode {
        "int" => Ok(false),
        "float" => Ok(true),
        other => Err(rt.fail(format!(
            "random() mode must be 'int' or 'float', got '{}'",
            other
        ))),
    }
}

fn random_int(rt: &Runtime, lo: i64, hi: i64, seeded: Option<u64>) -> ExecResult<Value> {
    if lo > hi {
        return Err(rt.fail(format!(
            "random() range start {} is greater than end {}",
            lo, hi
        )));
    }
    let span = (hi as i128) - (lo as i128) + 1;
    let bound: u64 = if span >= (1i128 << 64) {
        0
    } else {
        span as u64
    };
    let raw = match seeded {
        Some(seed) => {
            let mut rng = Rng::from_seed(seed);
            rng.below(bound)
        }
        None => {
            if bound == 0 {
                next_entropy_u64()
            } else {
                RNG.with(|cell| cell.borrow_mut().below(bound))
            }
        }
    };
    let value = (lo as i128) + (raw as i128);
    Ok(Value::Int(value as i64))
}

fn random_float(
    rt: &Runtime,
    lo: f64,
    hi: f64,
    seeded: Option<u64>,
) -> ExecResult<Value> {
    if !lo.is_finite() || !hi.is_finite() {
        return Err(rt.fail("random() float bounds must be finite"));
    }
    if lo > hi {
        return Err(rt.fail(format!(
            "random() range start {} is greater than end {}",
            lo, hi
        )));
    }
    if lo == hi {
        return Ok(Value::Float(lo));
    }
    let unit = match seeded {
        Some(seed) => {
            let mut rng = Rng::from_seed(seed);
            rng.unit_f64()
        }
        None => RNG.with(|cell| cell.borrow_mut().unit_f64()),
    };
    let mut out = lo + unit * (hi - lo);
    if !out.is_finite() {
        out = lo * (1.0 - unit) + hi * unit;
    }
    Ok(Value::Float(out))
}

fn builtin_random(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    arity(rt, "random", &args, 0, 4)?;

    if matches!(args.first(), Some(Value::Str(_))) {
        if args.len() > 2 {
            return Err(rt.fail("random(mode, seed?) takes at most 2 arguments"));
        }
        let is_float = parse_mode(rt, &args[0])?;
        let seeded = match args.get(1) {
            Some(v) => Some(hash_seed(v).map_err(|e| rt.fail(e))?),
            None => None,
        };
        return if is_float {
            random_float(rt, 0.0, 1.0, seeded)
        } else {
            random_int(rt, i64::MIN, i64::MAX, seeded)
        };
    }

    if args.is_empty() {
        return random_int(rt, i64::MIN, i64::MAX, None);
    }

    if args.len() < 2 {
        return Err(rt.fail(
            "random() expects no arguments, a mode string, or (start, end[, mode[, seed]])",
        ));
    }

    let lo = &args[0];
    let hi = &args[1];
    let explicit_mode = match args.get(2) {
        Some(v) => Some(parse_mode(rt, v)?),
        None => None,
    };
    let seeded = match args.get(3) {
        Some(v) => Some(hash_seed(v).map_err(|e| rt.fail(e))?),
        None => None,
    };
    let use_float = match explicit_mode {
        Some(f) => f,
        None => matches!(lo, Value::Float(_)) || matches!(hi, Value::Float(_)),
    };

    if use_float {
        let a = want_float(rt, lo, "random start")?;
        let b = want_float(rt, hi, "random end")?;
        random_float(rt, a, b, seeded)
    } else {
        if matches!(lo, Value::Float(_)) || matches!(hi, Value::Float(_)) {
            return Err(rt.fail("random() int bounds must be integers"));
        }
        let a = want_int(rt, lo, "random start")?;
        let b = want_int(rt, hi, "random end")?;
        random_int(rt, a, b, seeded)
    }
}