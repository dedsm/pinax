---
title: Open Pinax as an app
description: Have Pinax in the menu of your computer, in a window of its own, with no address to copy.
---

`pinax web` prints an address, which you open in your browser. The app does that for you: you pick Pinax from the menu of
your computer, and your day is there. It has every screen that `pinax web` has, and it works on the same store as the commands do. It is an extra: everything works without it. When you have no store yet, it [makes one with you](/pinax/tutorials/your-first-store/#make-the-store), or [brings the one you have](/pinax/guides/use-a-second-machine/#in-pinax).

It is a window and nothing more. It starts the Pinax you have installed and stops it when you close it. It brings a browser of its own, Electron, which is about 125 MB to download and 300 MB on the disk. It keeps nothing you read on the disk, only where its window was and how large.

## Add it

This is for who [installed Pinax](/pinax/tutorials/your-first-store/#install-pinax) without Nix, on Linux or on a Mac. Run it in a terminal:

```sh unrun="it asks before it writes"
pinax setup
```

It asks about [your agents and the reminders](/pinax/guides/connect-an-agent/) first, unless you have them. Then it asks `Add the Pinax app to your menu?`. Answer `y`. It fetches Electron from the people who make it, checks that it is the very one this Pinax was made with, and puts the app in your home. It needs no password. Pick Pinax from the menu. On a Mac it is in the `Applications` folder of your home.

`pinax setup --yes` asks nothing, and does not add the app: `pinax setup --yes --app` does. [An update from its page](/pinax/guides/look-after-the-store/#after-you-install-a-newer-pinax) brings the app up to date as well. After you install a newer Pinax in a terminal, either of these does. It downloads only when there is a newer Electron.

This takes the app away, after it asks about the rest:

```sh unrun="it asks before it takes anything away"
pinax setup --remove
```

## Add it with Home Manager

With [Home Manager](/pinax/guides/connect-an-agent/#with-home-manager), on Linux and on a Mac, add a line to the settings you have:

```nix
{
  programs.pinax.enable = true;
  programs.pinax.app.enable = true;
}
```

Switch to it, and pick Pinax from the menu. On a Mac it is with the applications of Home Manager, in the `Applications` folder of your home. To take it away, take the line out and switch again.

## On Ubuntu, give it leave

A browser shuts each page into a sandbox, so that a page cannot reach your computer. Since version 23.10, Ubuntu lets a program make one only when the administrator allows it. Until then you pick Pinax and no window opens. The app is never run without its sandbox.

**When `pinax setup` added it,** it says so before it asks, and prints the command that gives leave once the app is there. Run that one: it asks for your password, and holds after an update. It names the app's place in your home and no other. You can write there without a password, so a harmful program that already runs as you could put itself in that place and have the leave too. If you do not want that, go on with `pinax web`. Until you ran it, `pinax setup` says it again.

**With Home Manager,** use this one. It allows it to any program that Nix installs in a folder with Electron's name, so that it holds after an update. Whoever can install programs with Nix on this computer could give another program that name, so on a computer you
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

It holds after you start the computer again too. To take it back, whichever way you gave it, unload it and delete the file:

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
