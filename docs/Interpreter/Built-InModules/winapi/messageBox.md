# AYI Docs: Built-In Modules: winapi: messageBox

[NON-EXISTENT]

This function allows you to create a message box.

## messageBox

```ayi
messageBox(title, message, [icon])
```

The `icon` parameter is optional. If not provided, the message box will have no icon. If provided, it can be one of the following:

- `"error"`
- `"warning"`
- `"information"`
- `"question"`

## Example

```ayi
import:winapi

winapi.messageBox("Hello", "World", "info")
```

This will create a message box with the title "Hello", the message "World", and the icon "info".
