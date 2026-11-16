# Quiet Player

A simple desktop app for watching videos without a million annoying popups. Paste the link, hit play, and the site opens inside the app. If it asks you to prove you're human, you can do that there. No local service running in the background.

It blocks new windows, permission requests, and redirects away from the main site. The embedded player can still load from another domain, and ads inside the video or player might still show up. **Player only** hides the rest of the page; **Show page** brings it back. Fullscreen is in the toolbar, and F11 or Escape gets you out. Some sites, DRM, and weird players might not work.

Sites get a dark Staygold treatment using [Dark Reader](https://darkreader.org/). Its MIT license is in `vendor/darkreader`. The app doesn't deliberately invert the video itself.

## Build and run

Install a current stable [Rust toolchain](https://rustup.rs/), then:

```sh
cargo run --release
```

On Windows, the application uses the Microsoft Edge WebView2 Runtime. On Linux, it uses GTK 3 and WebKitGTK 4.1 development libraries to build, and their corresponding runtimes to run. For Fedora/Bazzite development environments the package names include `gtk3-devel`, `webkit2gtk4.1-devel`, `libsoup3-devel`, and `libxdo-devel`; other distributions use their own package names. WebView availability and anti-bot behavior differ by platform.

The generated Staygold icon is in `assets/quiet-player.png`. Do not rely on this app as a security boundary against malicious websites. It does not include a general-purpose ad blocker, browser extension system, or DRM bypass.
