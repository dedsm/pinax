{
  lib,
  stdenvNoCC,
  writeText,
  makeDesktopItem,
  electron,
  librsvg,
  libicns,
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
    fileset = lib.fileset.difference ../app ../app/package.json;
  };
  icon = ../docs/design/web-app/app-icon.svg;
  manifest = writeText "package.json" (
    builtins.replaceStrings [ "{{version}}" "{{pinax}}" ] [ version "${pinax}/bin/pinax" ] (
      builtins.readFile ../app/package.json
    )
  );
  entry = makeDesktopItem {
    name = "pinax";
    desktopName = "Pinax";
    comment = "Your second brain, in a window of its own";
    exec = "pinax-app";
    icon = "pinax";
    categories = [ "Office" ];
    startupWMClass = "pinax";
  };
in
stdenvNoCC.mkDerivation {
  pname = "pinax-app";
  inherit version;
  dontUnpack = true;
  nativeBuildInputs = lib.optionals isDarwin [
    librsvg
    libicns
    xcbuild
  ];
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
        for size in 16 32 128 256 512; do
          rsvg-convert --width $size --height $size ${icon} --output icon_$size.png
        done
        png2icns "$contents/Resources/electron.icns" icon_*.png
        for set in 'CFBundleName Pinax' 'CFBundleDisplayName Pinax' 'CFBundleIdentifier io.github.dedsm.pinax' \
          'CFBundleShortVersionString ${version}' 'CFBundleVersion ${version}'; do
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
        install -Dm644 ${icon} $out/share/icons/hicolor/scalable/apps/pinax.svg
        ln -s ${entry}/share/applications $out/share/applications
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
