# cemuhook-gyro-aim-linux
Linux-compatible, stripped down reimplementation of the `gamepad-mouse-and-server` example in https://github.com/zduny/pad-motion.

Basically, this allows you to use your mouse for gyro aiming in Wii U and Switch emulators, on Linux.

This implementation reads mouse input by reading a /dev/input device directly.

Support original Pad Motion developer zduny on Ko-Fi!

[![ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/O5O31JYZ4)

## How to Set Up in Yuzu-based emulators

- Run `cemuhook-gyro-aim-linux`.
- Navigate to the controls settings of your emulator. I recommend using the `Pro Controller` or `Handheld` as the emulated controller, as they only have one motion input.
- Near the bottom find `Motion 1`, click it, and shake the mouse until it says `cemuhookudp`. Your mouse has now been assigned as the motion device.

![image](https://raw.githubusercontent.com/giacomozama/cemuhook-gyro-aim-linux/refs/heads/main/.github/images/eden_settings.png)

- To lock the mouse to the emulator Window, make sure to enable mouse panning: set sensitivity to 1%, deadzone counterweight to 0%, and both stick decay values to 100%. By default, you can toggle mouse panning on and off (and thus lock/unlock your mouse from the window) with CTRL+F9 on Citron and Eden.
- Ensure your have enabled gyro aiming in your game's settings
 
 # How to build from source

You need Rust >= 2018.

```
cargo build --release

./target/release/cemuhook-gyro-aim-linux
```
