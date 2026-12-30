---
title: Open Pinax as an app
description: Have Pinax in the menu of your computer, in a window of its own, with no address to copy.
---

`pinax web` prints an address, which you open in your browser. The app does that for you: you pick Pinax from the menu of
your computer, and your day is there. It has every screen that `pinax web` has, and it works on the same store as the commands do. It is an extra: everything works without it.

It is a window and nothing more. It starts the Pinax you have installed and stops it when you close it. It brings a browser of its own, Electron, which is a few hundred megabytes. It keeps nothing you read on the disk, only where its window was and how large.

## Add it with Home Manager

For now the app comes with [Home Manager](/pinax/guides/connect-an-agent/#with-home-manager) alone, on Linux and on a Mac. Add a line to the settings you have:

```nix
{
  programs.pinax.enable = true;
  programs.pinax.app.enable = true;
}
```

Switch to it, and pick Pinax from the menu. On a Mac it is with the applications of Home Manager, in the `Applications` folder of your home. To take it away, take the line out and switch again.

## On Ubuntu, give it leave first

A browser shuts each page into a sandbox, so that a page cannot reach your computer. Since version 23.10, Ubuntu lets a program make one only when the administrator allows it. Until then you pick Pinax and no window opens. The app is never run without its sandbox.

This allows it to any program that Nix installs in a folder with Electron's name, so that it holds after an update. Whoever can install programs with Nix on this computer could give another program that name, so on a computer you
share with people you do not trust, leave it, and go on with `pinax web`. It asks for your password:

```sh unrun="it asks for the administrator's password"
sudo tee /etc/apparmor.d/pinax-app >/dev/null <<'EOF'
abi <abi/4.0>,
include <tunables/global>

profile pinax-app /nix/store/*-electron-unwrapped-*/libexec/electron/electron flags=(unconfined) {
  userns,
}
EOF
sudo apparmor_parser --replace /etc/apparmor.d/pinax-app
```

It holds after you start the computer again too. To take it back, unload it and delete the file:

```sh unrun="it asks for the administrator's password"
sudo apparmor_parser --remove /etc/apparmor.d/pinax-app
sudo rm /etc/apparmor.d/pinax-app
```

If you would rather not, go on with `pinax web` and your browser.

## The keys that are its own

In a browser, Ctrl+T, Ctrl+N and Ctrl+W open and close its tabs, so a session never gets them. In the app they reach the
program that runs in [the session](/pinax/guides/work-with-an-agent/), as Ctrl+L and Ctrl+R do. Anywhere else in the app:

| Keys | What they do |
|---|---|
| Ctrl+W | Close the window |
| Ctrl+R | Load the page again |
| Ctrl with plus, minus or 0 | Make everything larger, smaller, or as it was |

On a Mac it is Cmd in place of Ctrl, and Cmd+Q quits. The keys of the screens themselves are the same as in a browser: see [the keyboard shortcuts](/pinax/reference/keyboard-shortcuts/).

## When it does not show your day

The window says what happened, and what Pinax said about it, with the button `Start it again`. If it says that Pinax was not found, install Pinax again first. If it says that Pinax did not start, `pinax health` in a terminal has more.

When Pinax stops while something you wrote is not kept yet, the app asks before it takes the page away. Keep the page open, copy what you wrote, and load the page again with Ctrl+R.

When you close the window while something you wrote is not kept yet, the app asks first. A session goes on after the window is closed, and is there when you open it again.
