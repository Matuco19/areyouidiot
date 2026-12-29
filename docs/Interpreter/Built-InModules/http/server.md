# AYI Docs: Built-In Modules: http.server

[NON-EXISTENT]

The `http` module provides a simple HTTP server implementation in NeutronScript. It allows you to create a server that can handle HTTP requests and responses, making it suitable for building web applications or serving static files.

## Example Usage

```ayi
import:http

PORT = 8080

Handler = http.server.SimpleHTTPRequestHandler()

httpd = http.server.TCPServer("127.0.0.1", PORT, Handler)

http.serveForever(httpd) !# this allows to code never end/finish/stop until the http.stopServer() is called

print("server started")

```

## Functions

### `http.server.SimpleHTTPRequestHandler()`

Creates a simple HTTP request handler that can serve files from the current directory. It handles GET requests and serves files based on the request path.

### `http.server.TCPServer(host, port, handler)`

Creates a TCP server that listens on the specified host and port. The `handler` parameter is an instance of `SimpleHTTPRequestHandler` or any other request handler that implements the required methods.

### `http.serveForever(server)`

Starts the server and keeps it running indefinitely, handling incoming requests. This function blocks the current thread until the server is stopped.

### `http.stopServer(server)`

Stops the server gracefully, allowing it to finish processing any ongoing requests before shutting down. This is useful for cleaning up resources and ensuring a smooth shutdown of the server.

## Notes

The `http` module will not work if you don't use the `http.serveForever(server)` function, as it is responsible for keeping the server running and handling requests. If you want to stop the server, you can call `http.stopServer(server)`.
