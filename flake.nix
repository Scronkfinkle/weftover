{
  description = "Weftover, a native weaving draft editor";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = { self, nixpkgs }:
    let
      inherit (nixpkgs) lib;
      systems = [ "x86_64-linux" "aarch64-linux" "aarch64-darwin" ];
      eachSystem = f: lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});

      # winit, glow and rfd load these at run time, so they are never linked.
      runtimeLibs = pkgs: lib.optionals pkgs.stdenv.hostPlatform.isLinux (with pkgs; [
        libGL
        libxkbcommon
        wayland
        libx11
        libxcursor
        libxi
        libxrandr
        libxcb
        dbus.lib # file dialogs
      ]);
      # The browser version needs exactly the wasm-bindgen that Cargo.lock has.
      wasmBindgen = pkgs: pkgs.buildWasmBindgenCli rec {
        src = pkgs.fetchCrate {
          pname = "wasm-bindgen-cli";
          version = "0.2.130";
          hash = "sha256-9Og1O/6/VC3sc5hBjoIWBErmLW2UHGMsTQO+6+m/dng=";
        };
        cargoDeps = pkgs.rustPlatform.fetchCargoVendor {
          inherit src;
          inherit (src) pname version;
          hash = "sha256-j81sUf1m5yXU4FJfGj7GV+hdqVCV8mRmNb0QIsMCjqw=";
        };
      };
    in
    {
      packages = eachSystem (pkgs: {
        # A folder of static files for any web host.
        web = pkgs.rustPlatform.buildRustPackage {
          pname = "weftover-web";
          version = (lib.importTOML ./Cargo.toml).workspace.package.version;
          src = lib.fileset.toSource {
            root = ./.;
            fileset = lib.fileset.unions [ ./Cargo.toml ./Cargo.lock ./crates ./web ];
          };
          cargoLock.lockFile = ./Cargo.lock;
          nativeBuildInputs = [ pkgs.lld pkgs.binaryen (wasmBindgen pkgs) ];
          env.CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_LINKER = "wasm-ld";
          buildPhase = ''
            runHook preBuild
            cargo build --release --offline -p weftover --features public --target wasm32-unknown-unknown
            runHook postBuild
          '';
          doCheck = false;
          installPhase = ''
            runHook preInstall
            mkdir -p $out
            wasm-bindgen --target web --no-typescript --out-dir $out \
              target/wasm32-unknown-unknown/release/weftover.wasm
            wasm-opt -O2 --mvp-features --enable-bulk-memory --enable-bulk-memory-opt --enable-mutable-globals --enable-nontrapping-float-to-int --enable-sign-ext --enable-reference-types --enable-multivalue --enable-call-indirect-overlong $out/weftover_bg.wasm -o opt.wasm
            mv opt.wasm $out/weftover_bg.wasm
            # Names change with the contents, so browsers can cache them forever.
            hash=$(cat $out/weftover.js $out/weftover_bg.wasm web/boot.js | sha256sum | cut -c1-12)
            mv $out/weftover_bg.wasm $out/weftover-$hash.wasm
            substitute $out/weftover.js $out/weftover-$hash.js \
              --replace-fail weftover_bg.wasm weftover-$hash.wasm
            rm $out/weftover.js
            substitute web/boot.js $out/weftover-boot-$hash.js \
              --replace-fail ./weftover.js ./weftover-$hash.js
            substitute web/index.html $out/index.html \
              --replace-fail ./boot.js ./weftover-boot-$hash.js
            cp crates/app/assets/SourceSans3-LICENSE.md $out/
            runHook postInstall
          '';
          dontFixup = true;
        };
        default = pkgs.rustPlatform.buildRustPackage {
          pname = "weftover";
          version = (lib.importTOML ./Cargo.toml).workspace.package.version;
          src = lib.fileset.toSource {
            root = ./.;
            fileset = lib.fileset.unions [ ./Cargo.toml ./Cargo.lock ./crates ];
          };
          cargoLock.lockFile = ./Cargo.lock;
          nativeBuildInputs = [ pkgs.makeWrapper ];
          postFixup = lib.optionalString pkgs.stdenv.hostPlatform.isLinux ''
            wrapProgram $out/bin/weftover \
              --prefix LD_LIBRARY_PATH : ${lib.makeLibraryPath (runtimeLibs pkgs)}
          '';
          meta = {
            description = "A native weaving draft editor";
            homepage = "https://weftover.com";
            mainProgram = "weftover";
          };
        };
      });

      checks = eachSystem (pkgs: {
        package = self.packages.${pkgs.stdenv.hostPlatform.system}.default;
      });

      devShells = eachSystem (pkgs: {
        default = pkgs.mkShell {
          packages = with pkgs; [ cargo rustc rustfmt clippy rust-analyzer ];
          RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";
          LD_LIBRARY_PATH = lib.makeLibraryPath (runtimeLibs pkgs);
        };
      });

      formatter = eachSystem (pkgs: pkgs.nixfmt);
    };
}
