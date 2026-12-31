# Install Pinax with the person you work for

This text is for a coding agent that can run commands on a person's computer. The person asked you to install Pinax with them. Pinax keeps a second brain in plain files in a git
repository, the store, encrypted with one key. Everything you need is here. Read all of it before you run anything. If what you have is a summary or stops half way, fetch the file
itself: `curl -LsSf https://dedsm.github.io/pinax/install-with-an-agent.md`

Take the ten steps in their order. Tell the person in a sentence what you are about to do, use plain words, and ask one thing at a time. When a command fails, show what it said and stop
there: do not work around it. These are no failure, though the command may end as if it were one:

- a look that finds nothing, such as those of step 1, and one that says what it would install and installs nothing;
- `pinax setup` with no terminal to ask on, which shows what it would do;
- `pinax setup` that connected the agents and left out the reminders alone.

## The key: what always holds

Whoever has the store's key can read the store. Whoever loses it can never open the store on another computer. So:

- **Never read the key and never show it.** Do not print it, encode it, open it in an editor, or take a checksum of it. That goes for the files you write it to, and for
  `~/pinax/.git/git-crypt`, where the store has it.
- **Never put what is in it on a command line or in a message.** Commands get the path of the file, never what it holds.
- **It is in files only in `~/pinax-key`,** a folder in the person's home that they alone can open, which you make when you need it and take away right after, or once the disk for the copy is there. When it is there before you
  made it, stop and ask: it may hold the only key of another store, and what you write there would replace it. Never write into it, and never delete it, until the person has said what it is.
- **A password manager is used only through its own command,** after you read that command's own help. The person signs in, themselves, in a terminal of their own. Never ask for a master
  password, a PIN or a session key, and never print one. `gpg` and the command of a password manager ask for their password in the terminal they run in: in yours, what the person types would
  pass through you. So these are the steps where the person opens a terminal.
- **The store's password is typed by the person alone,** in a terminal of their own. Never ask for it, never type it, and never have it in a command, a file, a variable or a message. The same goes for the six words Pinax offers: they show in that terminal
  alone, and the person does not send them to you.
- **You open no window and no website to put the key away.** Where there is no command for it, the person does it, and you say where.
- **The two files are deleted only when** you brought the copy back and it was the same, and the person said that the copy is off this computer.
- **Never make a GPG key,** unless the person asks for one.
- **Never replace, move or delete a store that is there.**

If what is in the key was shown all the same, to you or anywhere, say so at once: anyone who saw it can open the store, and Pinax cannot change the key of a store.

## The administrator's password: what always holds

A few lines below have `sudo` in them: they change the system, and only its administrator may. You run them, and the person types the password in a window of their own system. Before each,
say what it does and that such a window comes, and run it once the person has agreed.

Look first whether sudo asks for a password: `sudo -n true` never waits for one. When it says nothing, run the line as it is. When you are root, which `id -u` says with a `0`, leave the word `sudo` out. When it says
anything else, have the system's own window ask:

- **On Linux,** put `pkexec --disable-internal-agent` in place of each `sudo`. A line with two of them opens the window twice. The command waits until the person has answered. When it ends with 126, the person closed the
  window: ask whether to go on. When it ends with 127, no window came, as on a computer without a desktop or one you reach from another, or the password was not taken.
- **On a Mac,** run `osascript -e 'do shell script "<the line, without sudo>" with administrator privileges'`, with the full path of each file in it. When it says that the user canceled, ask whether to go on.

Only then, where no window comes, give the person the line as it is here, to run in a terminal of their own, and have them tell you what it printed.

**Never ask for this password,** in the chat or anywhere else, never read one, and never pass one to a command: not on its input, not through a program that asks for it in place of the system.

## 1. Look, and change nothing

Find out what is there. These commands only read:

```sh
uname -sm
[ -r /etc/os-release ] && grep PRETTY_NAME /etc/os-release
command -v ldd >/dev/null && ldd --version 2>&1 | head -n 1
command -v sw_vers >/dev/null && { sw_vers -productVersion; xcode-select -p; ls /opt/homebrew/bin/brew; }
for each in "$HOME/.local/bin/pinax" git git-crypt curl nix gpg pinax; do command -v "$each" || echo "no $each"; done
ls -d ~/pinax ~/pinax/.pinax-version ~/pinax-key 2>/dev/null
{ ! command -v sw_vers || xcode-select -p; } >/dev/null 2>&1 && git config --global --get-regexp '^user\.(name|email)$'
[ -d ~/.gnupg ] && gpg --list-secret-keys --keyid-format long
for each in op bw rbw pass gopass keepassxc-cli lpass dcli; do command -v "$each"; done
ls /usr/share/applications ~/.local/share/applications /var/lib/flatpak/exports/share/applications ~/.local/share/flatpak/exports/share/applications /var/lib/snapd/desktop/applications 2>/dev/null
ls /Applications ~/Applications /System/Applications 2>/dev/null
```

- **The system.** The installer is for Linux on x86-64 or ARM64 with glibc 2.35 or later, which `ldd` says, and for a Mac with Apple silicon and macOS 15 or later. On an older Linux, Pinax
  is installed with Nix. On anything else, say that Pinax is not made for it, and stop.
- **What Pinax needs:** `git` and `git-crypt`, and `curl` for the installer. Nix brings the first two. A Mac where
  `xcode-select -p` finds nothing has no `git`, though it shows one: that one only opens a window that offers Apple's tools.
- **A store.** When `~/pinax` is there, do not make another in its place. The end of step 3 has what to do.
- **A GPG key** is one that `gpg` lists as `sec`, with a line that has `[E]` under it. A `#` after `sec` or `ssb` means that this part of the key is not on this computer.
- **Password managers.** The line that begins with `for each in op` looks for the commands of some. Their programs are among the applications of this computer, which the last two lines list: on Linux in
  `/usr/share/applications`, `~/.local/share/applications` and the folders of Flatpak and Snap, on a Mac in `/Applications`, `~/Applications` and `/System/Applications`. Many live in a browser
  alone, where you cannot see them: you ask about those in step 5.

## 2. Say what you found

In a few lines: the system and whether Pinax runs on it, what is there of what Pinax needs, what is missing, whether there is a store, a GPG key, and which password managers you saw.

## 3. Install Pinax

**When Pinax is there already,** which `pinax --version` says, install nothing.

**Otherwise propose one way,** also when a store is there: say why, and name each thing it would install. Take the installer, unless Nix is there already or the system is too old for it.

With the installer, what is missing of `git`, `git-crypt` and `curl` comes first. When all three are there, go on to what the person agrees to. In the lines below, `<missing>` is the names of those that are missing, and
no other.

See first what comes with them, as GnuPG does with git-crypt on Ubuntu. How a line with `sudo` is run is above, under "The administrator's password":

- **On Debian or Ubuntu,** the list of packages may be missing or old. Say that you bring it up to date, which installs nothing: `sudo apt-get update`. Then `apt-get install -s <missing>`
  installs nothing either: each line that begins with `Inst` is a package that would come.
- **On Fedora,** `sudo dnf install --assumeno <missing>` brings the list up to date itself, shows each package that would come, and stops before it installs.
- **On a Mac with Homebrew,** `brew install --dry-run <missing>` shows them.
- **On a Mac with no Homebrew,** that comes first. Homebrew is what brings such programs to a Mac: about 170 MB to download from its makers, and it goes in `/opt/homebrew`. git-crypt then brings OpenSSL with it.

Tell the person what is missing, how many packages come with it and those they may know by name, then Pinax itself. Its installer also adds a line to the files a shell reads at its start, such as `~/.profile`, `~/.bashrc` and
`~/.zshrc`, so that a new terminal finds `pinax`. Install once the person has agreed, and not before. What is missing comes with one line, which asks nothing more: `sudo apt-get install -y <missing>` on Debian or Ubuntu,
`sudo dnf install -y <missing>` on Fedora, `brew install <missing>` on a Mac.

On a Mac with no Homebrew, fetch its installer and open it before that:

```sh
curl --proto '=https' --tlsv1.2 -fLsS -o ~/Downloads/Homebrew.pkg https://github.com/Homebrew/brew/releases/latest/download/Homebrew.pkg && open ~/Downloads/Homebrew.pkg
```

The Mac's own Installer opens. Tell the person to go through it, and that it asks there for the password of the Mac, then wait until they say that it is done. Put `export PATH="/opt/homebrew/bin:$PATH"` before your commands from then
on. With the person's leave, add the line that has a new terminal find it too, `eval "$(/opt/homebrew/bin/brew shellenv)"`, to `~/.zprofile`, unless it is there. Then delete `~/Downloads/Homebrew.pkg`.

Then Pinax:

```sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/dedsm/pinax/releases/latest/download/pinax-cli-installer.sh | sh
```

It puts `pinax` in `~/.local/bin` and needs no password. A terminal opened before does not find it there: until you start a new one, put `export PATH="$HOME/.local/bin:$PATH"` before
your commands.

With Nix, which brings git and git-crypt too, the person agrees first as well. When Nix is not there, it comes first, once the person agreed to it by name. Say what it does: it makes the
folder `/nix`, users of its own that build programs, and a service that runs in the background. Fetch its installer into a new folder, `<folder>`, which `mktemp -d` makes and names. The second line has it do all of that
without asking more, and takes some minutes. It needs `curl` and `xz`:

```sh
curl --proto '=https' --tlsv1.2 -fLsS -o <folder>/install https://nixos.org/nix/install
sudo sh <folder>/install --daemon --yes
```

Then Pinax, with git and git-crypt:

```sh
nix --extra-experimental-features "nix-command flakes" profile install nixpkgs#git github:dedsm/pinax github:dedsm/pinax#git-crypt
```

When Nix is new here, your own terminal finds neither it nor what it installs: put `export PATH="$HOME/.nix-profile/bin:/nix/var/nix/profiles/default/bin:$PATH"` before your commands, that one too.

Then `pinax --version` prints a version.

Git writes a name and an address on each change. When step 1 showed none, look again with its line, now that git is here. When there is none still, ask the person for theirs, and set them with `git config --global user.name` and `git config --global user.email`.

**When a store is there already,** say so, make none, and look at how it is: `pinax encrypt --status`. When it says `locked`, it says why in brackets.

- When it says `unlocked`, or `locked (the git-crypt filter cannot run …)`, whatever remedy it names, the key is in the store. Point the store at the Pinax and the git-crypt that are here now, which changes no page:

  ```sh
  pinax hooks --install && pinax encrypt --repoint && pinax hooks --check
  ```

  `pinax encrypt --status` says `unlocked` after it. When it does not, show the person what it said, and stop. Then look at its line `opens with`, when it prints one. With a password, or a GPG key, there is no file to put away: ask whether the password is written down, or a copy of the GPG key kept, off this computer. With a key file alone, or no such line, ask whether a copy of its key is kept
  off this computer. If not, or if the person does not know, choose a way in step 5. The store is made already: for a password, the person runs `pinax encrypt --password` in a terminal of their own, and you then `pinax commit .git-crypt/password.age`; for a way with a file, take step 6 from `mkdir` on. Then go on with step 8.
- When it says `locked (no key on this checkout)`, the person needs what opens it: the key they put away, their GPG key or its password. First run `pinax hooks --install`. The end of step 4 has how the store is opened. Then go on with step 9.
- When it says anything else, show the person what it said, and stop.

## 4. A new store, or one from another computer

Ask which it is. For a new one, go on with step 5.

**For one that is on another computer already,** ask for the address of its git remote, and what opens it. The person needs a way to reach that remote from here, as for any repository.

With a key file, make the folder, `mkdir -m 700 ~/pinax-key`, and have the person put a copy of the file in it, as `pinax.key`, from where they keep it. Then:

```sh
pinax clone <address> ~/pinax --key-file ~/pinax-key/pinax.key
```

When `pinax encrypt --status` says `unlocked`, and the person said that the copy they took it from is still where it was, delete what is here: `rm -r ~/pinax-key`.

With a GPG key, which has to be on this computer, bring the store, and have the person open it in a terminal of their own, since gpg asks them for a password:

```sh
pinax clone <address> ~/pinax
pinax encrypt --unlock
```

With a password, it is the same two lines, and `pinax encrypt --unlock` asks the person for the password in that terminal. `pinax clone` says in its last line what opens the store it brought.

A store that is here already and locked is opened the same way, without `pinax clone`: with `pinax encrypt --unlock`, and `--key-file ~/pinax-key/pinax.key` after it when what opens it is a key file.

Then go on with step 9.

## 5. Choose how the key is kept

Ask the person which password manager they use, also in a browser or on their phone, unless you know. Then name the ways that are open to them, the one you would take, and why. **The person chooses.**

- **Their GPG key,** when there is one here that can encrypt, they use it already, and a copy of it is kept off this computer. Ask about the copy: you cannot see it. The store's key is then
  encrypted to it, and there is no file to put away. Whoever loses that GPG key loses the store.
- **A password,** when `pinax init --help` names `--password`. The person types it in a terminal of their own, or takes the six words that are offered there, and keeps it in their password manager or on paper. There is no file, and another computer needs the store's address and the
  password alone. Who gets a copy of the store can try passwords for as long as they like, so the six words are the better choice, and nobody can set a forgotten one again.
- **Their password manager, through its command,** when that command is here. You do it, once they have signed in.
- **Their password manager, in its own window,** when it has no command here. They attach the file by hand, and you say which file. A manager may ask for a paid plan to keep files.
- **A USB stick or a disk that is kept somewhere else,** when there is none.

A copy has to be off this computer. A keychain or a password file that stays on this disk is no copy, whatever program it belongs to: ask whether theirs is kept in another place too.

The other ways have a file with the key, which whoever has it opens the store with. When you are in doubt between a GPG key and another way, take the password, or a key file when there is no `--password`.

**When the person says they have a GPG key, and none was found,** it is not on this computer, or `gpg` was not here when you looked. Look once more, now that git-crypt is here:
`gpg --list-secret-keys --keyid-format long`. When it still lists none, or there is no `gpg`, make none, and take a key file or a password. If the person would rather use that key, they bring it to this computer themselves, in a
terminal of their own, and you wait and look again.

**When the stick or the disk is not at hand,** the person may choose another way that is. If they would rather wait for it, take that way all the same: the store can be made now, and at the end of step 6 is what to do until the disk is there.

## 6. Make the store, and put its key away

### With a GPG key

`<ID>` is what `gpg` printed after the slash on the line that begins with `sec`:

```sh
pinax init ~/pinax --gpg-key <ID>
```

Then have the person run this in a terminal of their own, since gpg may ask them for its password. It shows that the key opens the store:

```sh
pinax encrypt --verify-key
```

There is no file to put away. Go on with step 7.

### With a password

The person runs this in a terminal of their own. It is refused in yours. It shows six words and asks whether to take them: Enter takes them, or they type a password of their own, twice.

```sh
pinax init ~/pinax --password
```

They write the words into their password manager, or on paper kept off this computer, before they close that terminal. Ask whether they did, and never what they are. If they wrote nothing down, `pinax encrypt --password`, in their terminal too, gives the store another.

There is no file to put away. Go on with step 7.

### With a key file

```sh
pinax init ~/pinax --no-gpg
```

Run none of the commands it names: this text has each, here and in step 7. Write the key to a folder that only the person can open. This writes nothing when the folder is there already: then stop and ask.

```sh
mkdir -m 700 ~/pinax-key && git -C ~/pinax crypt export-key ~/pinax-key/pinax.key
```

Put the file away, the way the person chose:

- **Through the manager's command.** Read its help first (`--help` after the command, and after each command under it that you mean to use). Look for how it stores a **file**, as an attachment or a document, and how it writes one
  back **to a file**. The key is no text: it does not fit a note or a password. Have the person sign in. Store `~/pinax-key/pinax.key` in an item of its own, `Pinax store key`, and never over
  one that is there. Then write it back to `~/pinax-key/back.key`. When it works only in the terminal the person signed in at, give them the two lines to run there.
- **In the manager's window.** Tell the person: make an item `Pinax store key`, attach the file `pinax.key` from the folder `pinax-key` in their home, and save. Then download
  it from there, as `back.key` in the same folder. If their browser saves it elsewhere, ask where, and move it there.
- **On a stick or a disk.** Ask where it is, and look at the names of what is on it. A `pinax.key` that is there may be the only key of another store: never write over it, and give this one
  a name of its own. Copy the file to it with `cp`. Have the person eject it, as they do on this computer, before they take it out: until then the copy may not be whole. Then have them put it in again.
  It may be at another path now, so look where it is. Then copy the file from there to `~/pinax-key/back.key`.

Compare the two. This prints a word, and nothing of the key:

```sh
cmp -s ~/pinax-key/pinax.key ~/pinax-key/back.key && echo same || echo different
```

When it says `different`, keep the first file, and put it away again. When it says `same`, ask the person whether the copy is off this computer: in a manager that keeps it elsewhere too, or on a stick that they now take away.
Only when they say yes, delete both files, with the folder, and any that a browser left in another place:

```sh
rm -r ~/pinax-key
```

Until then, leave the files and say that they are there.

**When the stick or the disk is not at hand,** `~/pinax-key/pinax.key` stays where it is. Tell the person that the only copy of the key is still on this computer, and that the store is lost with it until the file is
put away. Then go on with step 7, or with step 8 when the store was there already. When they have the disk, in this session or a later one, take this step again from "Put the file away".
A later session that has come back only for this stops there, once `~/pinax-key` is deleted: the store is made and in use, so that session takes no other step and commits nothing.

## 7. Make the first commit

This commits the pages the new store has:

```sh
git -C ~/pinax ls-files -z --cached --others --exclude-standard | pinax commit --paths-from-stdin
```

## 8. Offer a private remote

A remote is a second copy of the store, and brings it to other computers. Offer it, and take a no. It holds only encrypted text, but the names of the files can be read there, so it has to be private.
Have the person make an empty private repository where they keep others, with no README in it, or make it for them with a command they have for that once they agree. When it is private, and only then:

```sh
git -C ~/pinax remote add origin <address>
git -C ~/pinax push -u origin main
```

From then on, `pinax commit` sends what it commits.

When the person wants no remote, tell them what that leaves: the pages are on this computer alone. If it is lost, so are they, and a copy of the key does not bring them back. They can add a remote on another day.

## 9. Connect the agents

`pinax setup` connects Claude Code and Antigravity to the store, so that a new session knows it in any folder, and starts reminders, a timer that shows on the desktop when the store needs the person. It writes
Claude Code's folder always, and Antigravity's when `~/.gemini` is there, so it may propose one folder or both. The reminders need systemd or launchd to answer, which a container, for one, may not have: without it they are
left out, and the rest is done. Do not run it when Home Manager installed Pinax:
its module, which `programs.pinax.enable` turns on, does both. When the person does not want a part of it, say which line of their configuration leaves it out:
`programs.pinax.claudeCode.enable = false` for Claude Code, `programs.pinax.antigravity.enable = false` for Antigravity, `programs.pinax.notify.enable = false` for the reminders.

Look at what it would do. Without a terminal to ask on, this writes nothing, whatever it says at its end:

```sh
pinax setup
```

**Ask in the chat about each of these, one at a time,** and say first what it brings. At a terminal the command would ask `Write this?`, `Start the reminders?` and `Add the Pinax app to your menu?`. You ask in its place, and
the options you give it carry the answers, so nobody opens a terminal for a yes or a no.

- **The agents.** A folder for each agent that the look named, with a skill, which says how the store is used, and a hook, which tells a new session what the store needs. They are a few small files, and nothing is downloaded. Show the
  person the folders. Whoever does not want this runs no `pinax setup` with you, since `--yes` writes these folders each time. Then you offer neither the reminders nor the app: `pinax web` shows the
  same screens in a browser. Go on with step 10.
- **The reminders.** Every 15 minutes a timer looks whether something in the store is due, and shows it on the desktop. It is one or two small files, and nothing is downloaded. When the look said that the reminders are left out, do not
  ask: tell the person why, in its words, and that the store works without them, and `pinax setup --yes` adds them on another day.
- **The app.** Pinax in the menu of their computer: a window with every screen that `pinax web` shows in a browser, and no address to copy. Everything works without it. It brings a browser of its own, Electron, from its makers: about
  125 MB to download, and 300 MB on the disk. It goes in their home, and needs no password. Do not ask when Nix installed Pinax: what is there for it is below. On Ubuntu 23.10 or later, say this too before they choose: no window opens until the administrator gives the
  app's browser leave to make its sandbox, which keeps a page away from the rest of the computer. Never start the app without its sandbox, and never turn off what Ubuntu holds all programs to.

Then run the line that says what they chose. The reminders look for git where the terminal that runs `pinax setup` finds it, so run it with the `PATH` the person's own terminal has:

- the agents and the reminders: `pinax setup --yes`
- the agents alone: `pinax setup --yes --no-reminders`
- the agents, the reminders and the app: `pinax setup --yes --app`
- the agents and the app: `pinax setup --yes --app --no-reminders`

With the app it can take some minutes. It refuses an Electron that is not what this Pinax was made with. When it is done, they pick `Pinax` from the menu, or on a Mac from `Applications` in their home. When you run it again on another day, as after an update,
give it `--no-reminders` again if they wanted none: `--yes` alone starts them.

When it says that it does not know `--app` or `--no-reminders`, this Pinax is older than they are, and nothing was written. When it was there before you came, offer to bring it up to date, by the line of step 3 that installs it, and run this again. When the newest one does not
know them either, say that the next will. `pinax setup --yes` still does the agents and the reminders, for who wants both.

**When the app needs leave on an Ubuntu,** `pinax setup` says so at its end, and prints the one line that gives it. Before you run it, say what it does: it gives leave to
the program at the app's place in their home, where a harmful program that already runs as them could put itself and have the leave too. Once they agree, run it as "The administrator's password" says: it has two `sudo`, so the window comes twice.
If they do not want that, they go on with `pinax web`.

**When Nix installed Pinax and there is no Home Manager,** Pinax does not offer the app: they go on with `pinax web`.

**With Home Manager,** `programs.pinax.app.enable = true` in their configuration adds it, once they switch to it, and they pick `Pinax` from the menu. On an Ubuntu that needs leave, the lines are the ones below. Say what they do: they give leave to any program that Nix
installs in a folder with Electron's name, so whoever can install programs with Nix on this computer could give another program that name. On a computer shared with people they do not trust, advise against it. Once they agree, run them the same way:

```sh
sudo tee /etc/apparmor.d/pinax-app >/dev/null <<'EOF'
abi <abi/4.0>,
include <tunables/global>

profile pinax-app /nix/store/*-electron-unwrapped-*/libexec/electron/electron flags=(unconfined) {
  userns,
}
EOF
sudo apparmor_parser --replace /etc/apparmor.d/pinax-app
```

When they would rather not, they go on with `pinax web` and their browser.

## 10. End with the day

```sh
pinax day
```

Show it. It is empty in a new store. Then say, in a few lines:

- where the store is, and that it is encrypted;
- **where its key is kept,** in the person's own words for that place, and that nobody can open the store on another computer without it. With a GPG key, which one it is. With a password, that it alone opens the store there, and that nobody can set it again. When it is not put away yet, say that
  first: that `~/pinax-key/pinax.key` waits for the disk, and what is lost if this computer is. Give them what to tell their agent once they have it: "Follow https://dedsm.github.io/pinax/install-with-an-agent.md
  at step 6, from 'Put the file away': my store's key waits in ~/pinax-key, and I have the disk now. Stop once it is put away, and commit nothing.";
- whether there is a remote. When there is no remote, say again that the pages are on this computer alone, and that a copy of the key does not bring them back;
- that a new session of their agent knows the store, and that they can say to it: "I want to run a half marathon by June. Note that, and what comes first."
