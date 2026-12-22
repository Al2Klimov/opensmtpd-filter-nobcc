{
  lib,
  pkg-config,
  gmime3,
  glib,
  rustPlatform,
  llvmPackages,
}:

let
  cargoToml = builtins.fromTOML (builtins.readFile ./Cargo.toml);
in
rustPlatform.buildRustPackage {
  pname = cargoToml.package.name;
  version = cargoToml.package.version;

  src = builtins.path {
    path = ./.;
    name = "source";
    filter = path: type: baseNameOf path != ".git" && baseNameOf path != "target";
  };

  cargoLock.lockFile = ./Cargo.lock;

  nativeBuildInputs = [ pkg-config ];
  buildInputs = [ gmime3 glib ];

  LIBCLANG_PATH = "${llvmPackages.libclang.lib}/lib";
  BINDGEN_EXTRA_CLANG_ARGS = "-I${lib.getDev glib}/include/glib-2.0 -I${glib.out}/lib/glib-2.0/include";

  meta = {
    license = lib.licenses.gpl3Only;
    mainProgram = cargoToml.package.name;
  };
}
