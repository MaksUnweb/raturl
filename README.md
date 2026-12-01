# raturl

A terminal-based HTTP client built with Rust and Ratatui.

Send requests, edit headers and JSON bodies, and inspect responses without
leaving your terminal.

![raturl interface](screenshots/request_tab.png)

## Features

- Send **GET**, **POST**, **PUT**, and **DELETE** requests.
- Edit request headers and body as JSON.
- Inspect the response body, headers, size, and request time.
- Navigate the interface using keyboard shortcuts.

## Installation

### From crates.io

```sh
cargo install raturl
```

### From source

Requires Rust and Cargo. Install them via [rustup](https://rustup.rs/) if needed.

```sh
git clone https://github.com/MaksUnweb/raturl.git
cd raturl
cargo install --path .
```

## Usage

Start the application:

```sh
raturl
```

On the **Request** tab, select a method, enter a URL, and add headers or a
request body as JSON. Press **Ctrl + S** to send the request, then open the
**Response** tab to inspect the result.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| `Alt + 1`, `2`, or `3` | Switch tabs |
| `Tab` | Move focus between elements on the Request tab |
| `Ctrl + S` | Send the request from the Request tab |
| `I` | Enter input mode when an input field is focused |
| `↑` / `↓` | Scroll content, including the response body |

## Roadmap

- [ ] Receive cookies from responses.
- [ ] Send requests with cookies loaded from a file.

## License

Licensed under either of:

- [MIT License](LICENSE-MIT)
- [Apache License, Version 2.0](LICENSE-APACHE)

## Some screenshots:


![raturl interface](screenshots/help_tab.png)
![raturl interface](screenshots/response_tab.png)
