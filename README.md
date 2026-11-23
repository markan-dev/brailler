# Brailler

<!--toc:start-->
- [Brailler](#brailler)
  - [Overview](#overview)
  - [Features](#features)
  - [Prerequisites](#prerequisites)
  - [Using Nix](#using-nix)
  - [Running](#running)
    - [Development](#development)
    - [Production](#production)
  - [License](#license)
<!--toc:end-->

## Overview

![showcase](examples/showcase.gif)

> [!WARNING]
> This project is currently under development.

**Brailler** provides instant translation from polish Braille to black print.

It allows Braille input using the `F`/`D`/`S` and `J`/`K`/`L` keys, matching the
[Perkins Brailler](https://en.wikipedia.org/wiki/Perkins_Brailler) key layout for authentic practice.

> [!NOTE]
> This project is hosted on <https://markan.codeberg.page/brailler>.

## Features

- **Real-time translation**
- **Multiple notations:**
  - literal (1st grade)
  - literal (2nd grade) (not implemented)
  - mathematical (not implemented)
  - chemical (not implemented)
- **Miss-click alerts**
- **Input dot-grid display**
- **Offline functionality**

## Prerequisites

- [rust](https://rust-lang.org/)
- [trunk](https://trunk-rs.github.io/trunk/)

## Using Nix

If you use Nix run:

```bash
nix develop
```

This automatically installs all dependencies.

## Running

### Development

Start the development server with hot-reload:

```bash
trunk serve --open
```

The application will be available at <http://localhost:8080>.

### Production

Create an optimized production build:

```bash
trunk build --release
```

The compiled output will be in the `dist/` directory.

## License

This project is licensed under the `MIT` License.
See the [LICENSE](LICENSE) file for details.
