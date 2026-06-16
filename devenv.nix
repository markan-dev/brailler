{
  pkgs,
  lib,
  ...
}: {
  env = {
    RUSTFMT = lib.getExe pkgs.yew-fmt;
  };

  packages = with pkgs; [
    trunk
  ];

  languages.rust = {
    enable = true;
    toolchainFile = ./rust-toolchain.toml;
  };
}
