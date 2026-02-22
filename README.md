# Ray Tracer in One Weekend

A Rust implementation of a ray tracer based on the book [_Ray Tracing in One Weekend_](https://raytracing.github.io/books/RayTracingInOneWeekend.html).

## Overview

This project implements a simple ray tracing renderer from scratch, following the "Ray Tracing in One Weekend" guide cited above. I made this project to learn Rust, and I made a ray tracer in every language I've learned for now so that was a natural choice. It is the first time following this guide tho. The multi threading part was entirely done by AI, and I do not understand it fully, so that part is probabbly poorly written, and I might even remove it later on when adding more features.

## Features

- Basic ray tracing engine
- Sphere rendering
- Camera implementation
- Material system (diffuse, metal, dielectric)
- Antialiasing
- Scene composition in external file (TOML format)
- Multithreading for faster rendering (using Rayon)

## Getting Started

### Clone or download this repository
```sh
git clone https://github.com/bouDeScotch/ray-tracer-in-one-weekend.git
cd ray-tracer-in-one-weekend
```

### Build and run
Use Cargo to build and run the project:
```sh
cargo run --release
```
Note: Running in release mode is NEEDED, ray tracing is too slow otherwise.
This will generate an image file named `output.png` in the project directory.


## Reference

This project follows the excellent tutorial by Peter Shirley:
[_Ray Tracing in One Weekend_](https://raytracing.github.io/books/RayTracingInOneWeekend.html)

## License

See the original book for educational licensing information.