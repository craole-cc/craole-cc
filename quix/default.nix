{
  description ? "quix development shell",
  system ? builtins.currentSystem,
}: let
  flake = builtins.getFlake (toString ./.);
in {
  inherit description;
  devShell = flake.devShells.${system}.default;
  formatter = flake.formatter.${system};
}
