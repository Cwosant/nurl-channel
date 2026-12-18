# options.nix
# options, shared between macOS and linux
{ name, ... }:
{ lib, ... }:
let
  mkDisableOption = desc: lib.mkEnableOption desc // { default = true; };
in
{
  options.${name} = {
    enable = mkDisableOption "add ${name} support";
    package.enable = mkDisableOption "${name} in systemPackages";
  };
}
