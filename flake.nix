{
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs =
    { self, nixpkgs }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      llvm = pkgs.llvmPackages_18;
    in
    {
      devShells.${system}.default = pkgs.mkShell {
        packages = [ llvm.lld ];

        CC_wasm32_unknown_unknown = "${llvm.clang-unwrapped}/bin/clang";
        AR_wasm32_unknown_unknown = "${llvm.llvm}/bin/llvm-ar";
        CFLAGS_wasm32_unknown_unknown = "-isystem ${llvm.clang-unwrapped.lib}/lib/clang/18/include";

        hardeningDisable = [ "all" ];
      };
    };
}
