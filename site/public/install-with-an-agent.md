# Install Pinax with the person you work for

This text is for a coding agent that can run commands on a person's computer. The person asked you to install Pinax with them. Pinax keeps a second brain in plain files in a git
repository, the store, encrypted with one key. Everything you need is here. Read all of it before you run anything. If what you have is a summary or stops half way, fetch the file
itself: `curl -LsSf https://dedsm.github.io/pinax/install-with-an-agent.md`

Take the ten steps in their order. Tell the person in a sentence what you are about to do, use plain words, and ask one thing at a time. When a command fails, show what it said and stop
there: do not work around it.

## The key: what always holds

Whoever has the store's key can read the store. Whoever loses it can never open the store on another computer. So:

- **Never read the key and never show it.** Do not print it, encode it, open it in an editor, or take a checksum of it. That goes for the files you write it to, and for
  `~/pinax/.git/git-crypt`, where the store has it.
- **Never put what is in it on a command line or in a message.** Commands get the path of the file, never what it holds.
- **It is in files only in `~/pinax-key`,** a folder in the person's home that they alone can open, which you make when you need it and take away right after. When it is there before you
  made it, stop and ask: it may hold the only key of another store, and what you write there would replace it. Never write into it, and never delete it, until the person has said what it is.
- **A password manager is used only through its own command,** after you read that command's own help. The person signs in, themselves, in a terminal of their own. Never ask for a master
  password, a PIN or a session key, and never print one.
- **You open no window and no website to put the key away.** Where there is no command for it, the person does it, and you say where.
- **The two files are deleted only when** you brought the copy back and it was the same, and the person said that the copy is off this computer.
- **Never make a GPG key,** unless the person asks for one.
- **Never replace, move or delete a store that is there.**

If what is in the key was shown all the same, to you or anywhere, say so at once: anyone who saw it can open the store, and Pinax cannot change the key of a store.

## 1. Look, and change nothing

Find out what is there. These commands only read:

```sh
uname -sm
[ -r /etc/os-release ] && grep PRETTY_NAME /etc/os-release
command -v ldd >/dev/null && ldd --version 2>&1 | head -n 1
command -v sw_vers >/dev/null && sw_vers -productVersion
for each in "$HOME/.local/bin/pinax" git git-crypt curl nix gpg pinax; do command -v "$each" || echo "no $each"; done
ls -d ~/pinax ~/pinax/.pinax-version ~/pinax-key 2>/dev/null
git config --global --get-regexp '^user\.(name|email)$'
[ -d ~/.gnupg ] && gpg --list-secret-keys --keyid-format long
for each in op bw rbw pass gopass keepassxc-cli lpass dcli; do command -v "$each"; done
```

- **The system.** The installer is for Linux on x86-64 or ARM64 with glibc 2.35 or later, which `ldd` says, and for a Mac with Apple silicon and macOS 15 or later. On an older Linux, Pinax
  is installed with Nix. On anything else, say that Pinax is not made for it, and stop.
- **What Pinax needs:** `git` and `git-crypt`, and `curl` for the installer. Nix brings the first two.
- **A store.** When `~/pinax` is there, do not make another in its place. The end of step 3 has what to do.
- **A GPG key** is one that `gpg` lists as `sec`, with a line that has `[E]` under it. A `#` after `sec` or `ssb` means that this part of the key is not on this computer.
- **Password managers.** The last line looks for the commands of some. Look for their programs too, among the applications of this computer. Many live in a browser alone, where you
  cannot see them: you ask about those in step 5.

## 2. Say what you found

In a few lines: the system and whether Pinax runs on it, what is there of what Pinax needs, what is missing, whether there is a store, a GPG key, and which password managers you saw.

## 3. Install Pinax

**When Pinax is there already,** which `pinax --version` says, install nothing.

**Otherwise propose one way,** also when a store is there: say why, and name each thing it would install. Take the installer, unless Nix is there already or the system is too old for it. Install once the person has agreed, and not before.

With the installer, first bring what is missing of git, git-crypt and curl: `sudo apt install git git-crypt curl` on Debian or Ubuntu, `sudo dnf install git git-crypt curl` on Fedora,
`brew install git git-crypt` on a Mac with Homebrew. Where that asks for a password, have the person run the line in a terminal of their own, and type it there. Then:

```sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/dedsm/pinax/releases/latest/download/pinax-cli-installer.sh | sh
```

It puts `pinax` in `~/.local/bin` and needs no password. A terminal opened before does not find it there: until you start a new one, put `export PATH="$HOME/.local/bin:$PATH"` before
your commands.

With Nix, which brings git and git-crypt too. When Nix is not there, it comes first, once the person agreed to it by name: they run
`curl --proto '=https' --tlsv1.2 -L https://nixos.org/nix/install | sh -s -- --daemon` in a terminal of their own, where it asks for their password, and open a new one after. Then:

```sh
nix --extra-experimental-features "nix-command flakes" profile install nixpkgs#git github:dedsm/pinax github:dedsm/pinax#git-crypt
```

When Nix is new here, your own terminal finds neither it nor what it installs: put `export PATH="$HOME/.nix-profile/bin:/nix/var/nix/profiles/default/bin:$PATH"` before your commands, that one too.

Then `pinax --version` prints a version.

Git writes a name and an address on each change. When step 1 showed none, ask the person for theirs, and set them with `git config --global user.name` and `git config --global user.email`.

**When a store is there already,** say so, make none, and look at how it is: `pinax encrypt --status`. When it says `locked`, it says why in brackets.

- When it says `unlocked`, or `locked (the git-crypt filter cannot run …)`, whatever remedy it names, the key is in the store. Point the store at the Pinax and the git-crypt that are here now, which changes no page:

  ```sh
  pinax hooks --install && pinax encrypt --repoint && pinax hooks --check
  ```

  `pinax encrypt --status` says `unlocked` after it. When it does not, show the person what it said, and stop. Then ask whether a copy of its key is kept off this computer. If not, or if the person does not know, choose a way with a file in step 5, and take step 6 from `mkdir` on: the store is made already. Then go on with step 8.
- When it says `locked (no key on this checkout)`, the person needs the key they put away, or their GPG key. First run `pinax hooks --install`. The end of step 4 has how the store is opened. Then go on with step 9.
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

A store that is here already and locked is opened the same way, without `pinax clone`: with `pinax encrypt --unlock`, and `--key-file ~/pinax-key/pinax.key` after it when what opens it is a key file.

Then go on with step 9.

## 5. Choose how the key is kept

Ask the person which password manager they use, also in a browser or on their phone, unless you know. Then name the ways that are open to them, the one you would take, and why. **The person chooses.**

- **Their GPG key,** when there is one here that can encrypt, they use it already, and a copy of it is kept off this computer. Ask about the copy: you cannot see it. The store's key is then
  encrypted to it, and there is no file to put away. Whoever loses that GPG key loses the store.
- **Their password manager, through its command,** when that command is here. You do it, once they have signed in.
- **Their password manager, in its own window,** when it has no command here. They attach the file by hand, and you say which file. A manager may ask for a paid plan to keep files.
- **A USB stick or a disk that is kept somewhere else,** when there is none.

A copy has to be off this computer. A keychain or a password file that stays on this disk is no copy, whatever program it belongs to: ask whether theirs is kept in another place too.

When you are in doubt between a GPG key and a key file, take the key file.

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

### With a key file

```sh
pinax init ~/pinax --no-gpg
```

It prints two commands. The first is for step 7. In place of the second, write the key here, so that only the person can open it. This writes nothing when the folder is there already: then stop and ask.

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
  a name of its own. Copy the file to it with `cp`, and have the person take it out and put it in again. Then copy it from there to `~/pinax-key/back.key`.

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

## 7. Make the first commit

It is the first command that `pinax init` printed:

```sh
git -C ~/pinax ls-files -z --cached --others --exclude-standard | pinax commit --paths-from-stdin
```

## 8. Offer a private remote

A remote is a second copy of the store, and brings it to other computers. Offer it, and take a no. It holds only encrypted text, but the names of the files can be read there, so it has to be private.
Have the person make an empty private repository where they keep others, with no README in it, or make it for them with a command they have for that once they agree. When it is private, and only then:

```sh
git -C ~/pinax remote add origin <address>
git -C ~/pinax push -u origin --all
```

From then on, `pinax commit` sends what it commits.

## 9. Connect the agents

`pinax setup` connects Claude Code and Antigravity to the store, so that a new session knows it in any folder, and starts reminders, a timer that shows on the desktop when the store needs the person. Skip this when Home Manager installed Pinax:
its module, which `programs.pinax.enable` turns on, does both. When the person does not want a part of it, say which line of their configuration leaves it out:
`programs.pinax.claudeCode.enable = false` for Claude Code, `programs.pinax.antigravity.enable = false` for Antigravity, `programs.pinax.notify.enable = false` for the reminders.

```sh
pinax setup
```

Without a terminal to ask on, it says what it would write, and writes nothing. Show that to the person. When they want both, `pinax setup --yes` does it. When they want one of the two, have them run `pinax setup` in a
terminal of their own, where it asks about each: `Write this?` is about the agents, and `Start the reminders?` about the reminders.

## 10. End with the day

```sh
pinax day
```

Show it. It is empty in a new store. Then say, in a few lines:

- where the store is, and that it is encrypted;
- **where its key is kept,** in the person's own words for that place, and that nobody can open the store on another computer without it. With a GPG key, which one it is;
- whether there is a remote;
- that a new session of their agent knows the store, and that they can say to it: "I want to run a half marathon by June. Note that, and what comes first."
