# 🌐 what-just-sent
A small web page that shows the request your browser sends, with a plain-language note on each part. Click [here](https://what-just-sent.onrender.com/) to visit the page.

## 🎯 Purpose
This project is for **learning Backend development basics with Rust programming language.**

## ⚙️ Build and run

You need [Rust and Cargo](https://rustup.rs) installed.

```sh
git clone https://github.com/BitBranchi/what-just-sent/
cd what-just-sent/backend
cargo run
```

Then open http://127.0.0.1:3000 in your browser. Press Ctrl+C to stop.

Try adding a query to the address: http://127.0.0.1:3000/?color=purple

### Run the tests

```sh
cargo test
```

### Release build

```sh
cargo build --release
./target/release/backend
```

### Notes

- Run these commands from inside `backend/`, because the server looks for the page in `../frontend`.
- It listens on `127.0.0.1:3000` by default. If the `PORT` environment variable is set, it listens on `0.0.0.0` with that port, which makes it reachable from other devices.
- Some Headers don't have note for them which will be improved in future.
