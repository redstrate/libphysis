# libphysis

C bindings for [Physis](https://github.com/redstrate/Physis), a library for reading and writing FFXIV data.

## Usage

Run `cargo build`, and it will generate the bindings under `target/public`. There should also be a static library to link to. 

There's currently no documentation specifically for C/C++, instead refer to the [Rust API documentation](https://docs.xiv.zone/docs/physis/). If it's unclear how the function plugs back into Rust, libphysis is simple enough to read the source code.

## Contributing & Support

Submitting patches to help fix bugs or add functionality is appreciated. Filing issues is useful too, but I do this in my free time so please don't expect professional support.

This project follows the [standard AI policy for all xiv.zone projects](https://xiv.zone/ai-policy): it is not allowed.

## License

![GPLv3](https://www.gnu.org/graphics/gplv3-127x51.png)

This project is licensed under the [GNU General Public License 3](LICENSE). Some code or assets may be licensed
differently, please refer to the [REUSE](https://reuse.software/spec/) metadata.
