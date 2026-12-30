{
  lib,
  stdenvNoCC,
  writeText,
  desktop-file-utils,
  electron,
  xcbuild,
  # The pinax the app starts, by absolute path: an app picked from a menu has not a terminal's PATH.
  pinax,
}:

# The app (app/, D-089): its own few files beside Electron as nixpkgs has it. Nothing here gives Electron an argument, so
# none can take its sandbox away.
let
  inherit (stdenvNoCC.hostPlatform) isDarwin;
  version = (lib.importTOML ../Cargo.toml).workspace.package.version;
  files = lib.fileset.toSource {
    root = ../app;
    fileset = lib.fileset.difference ../app (
      lib.fileset.unions [
        ../app/package.json
        ../app/setup
      ]
    );
  };
  manifest = writeText "package.json" (
    builtins.replaceStrings [ "{{version}}" "{{pinax}}" ] [ version "${pinax}/bin/pinax" ] (
      builtins.readFile ../app/package.json
    )
  );
  # What is said of the app to a menu and to a Mac, which `pinax setup` writes too (app/setup/, D-094).
  entry = writeText "pinax.desktop" (
    builtins.replaceStrings [ "{{exec}}" "{{icon}}" ] [ "pinax-app" "pinax" ] (
      builtins.readFile ../app/setup/pinax.desktop
    )
  );
  bundle = lib.importJSON ../app/setup/bundle.json // {
    CFBundleShortVersionString = version;
    CFBundleVersion = version;
  };
in
stdenvNoCC.mkDerivation {
  pname = "pinax-app";
  inherit version;
  dontUnpack = true;
  nativeBuildInputs = [ (if isDarwin then xcbuild else desktop-file-utils) ];
  installPhase =
    if isDarwin then
      ''
        contents=$out/Applications/Pinax.app/Contents
        mkdir -p $out/Applications
        cp -R ${electron}/Applications/Electron.app $out/Applications/Pinax.app
        chmod -R u+w $out/Applications/Pinax.app
        rm "$contents/Resources/default_app.asar"
        cp -r ${files} "$contents/Resources/app"
        chmod u+w "$contents/Resources/app"
        cp ${manifest} "$contents/Resources/app/package.json"
        cp ${../app/setup/pinax.icns} "$contents/Resources/electron.icns"
        for set in ${lib.escapeShellArgs (lib.mapAttrsToList (key: value: "${key} ${value}") bundle)}; do
          PlistBuddy -c "Set :$set" "$contents/Info.plist"
        done
        PlistBuddy -c 'Delete :ElectronAsarIntegrity' "$contents/Info.plist"
      ''
    else
      ''
        mkdir -p $out/bin $out/share
        cp -r ${files} $out/share/pinax-app
        chmod u+w $out/share/pinax-app
        cp ${manifest} $out/share/pinax-app/package.json
        install -Dm644 ${../app/setup/pinax.svg} $out/share/icons/hicolor/scalable/apps/pinax.svg
        install -Dm644 ${entry} $out/share/applications/pinax.desktop
        desktop-file-validate $out/share/applications/pinax.desktop
        printf '#!%s\nexec %s %s\n' ${stdenvNoCC.shell} ${lib.getExe electron} $out/share/pinax-app > $out/bin/pinax-app
        chmod +x $out/bin/pinax-app
      '';
  meta = {
    description = "Pinax in a window of its own";
    homepage = "https://github.com/dedsm/pinax";
    license = lib.licenses.mit;
    platforms = lib.platforms.unix;
  };
}
