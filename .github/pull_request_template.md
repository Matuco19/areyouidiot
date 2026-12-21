## What changed?

<!-- Summarize the change and its reason. -->

## Related issue

Closes #(issue number)

## Validation

Executed the following:

```bash
cargo check
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test

# if you executed more commands, tests, or manual checks, you can add these below this comment:
```

And all passed.

## Checks

- [ ] This pull request did not use AI to generate, modify, or remove code in the codebase (see AI use rules at: [AI USE](https://github.com/Matuco19/areyouidiot/blob/master/CONTRIBUTING.md))
- [ ] I ran the validation listed above
- [ ] I added comments only in codes with non-obvious logic
- [ ] I reviewed the diff and removed unrelated changes
- [ ] I used the existing issue/PR templates where applicable
- [ ] My PR is focused and reviewable

### Documentation

- [ ] No documentation changes were needed
- [ ] I updated the relevant documentation

### Tests

- [ ] No tests changes were needed
- [ ] I added or updated tests when applicable
