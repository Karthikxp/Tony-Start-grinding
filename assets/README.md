# Animation Assets

Two frames per theme, all square PNGs with transparency:

- `frame1.png` / `frame2.png`: for dark menu bars (hammer raised / hammer down)
- `frame1-blackpng.png` / `frame2-black.png`: high-contrast black versions for light menu bars

## Image requirements
- PNG with transparency, square, any size (the current ones are 3328×3328)
- `rust/build.rs` scales them to 44×44 (22pt at retina) at compile time and embeds them in the binary
- Keep both frames of a pair framed the same way so the animation doesn't jump

All four files must exist or the build fails. After changing a frame, rebuild (`cargo build --release` or `rust/package.sh --install`).
