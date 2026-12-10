{
  description = "neemu";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";
  };

  outputs = { self, nixpkgs }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      devShell = pkgs.mkShell {
        nativeBuildInputs = with pkgs; [ pkg-config cargo rustc rustfmt clippy ];
      };
    in
    {
      checks.${system}.devShell = devShell;

      devShells.${system}.default = devShell;

      metadata = {
        copyrightHolder = "Nice Thoughts Ranch";
        description = "neemu";
        format = "link-target/1";
        license = "Apache-2.0";
        name = "neemu";
        path = ".";
        revision = "8b3ce7bbbc386008bdb5f2178b21f7a1087a6339";
        source = "https://github.com/NTRanch/neemu";
        status = "enrolled";
        target = "https://github.com/NTRanch/neemu";
      };
    };
}
