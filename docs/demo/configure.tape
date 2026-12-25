Output docs/user/assets/configure.gif

Require tagver
Require git

Set Shell "bash"
Set FontSize 18
Set Width 1100
Set Height 540
Set Padding 20
Set Theme "Catppuccin Mocha"
Set TypingSpeed 35ms

Hide
Type `unset CFG_DIR; CFG_DIR=$(mktemp -d /tmp/tagver-cfg.XXXXXX) && cd "$CFG_DIR" || { [ -z "${CFG_DIR:-}" ] || rm -rf "$CFG_DIR"; exit 1; }`
Enter
Type `git init -q && git config user.name 'Demo Author' && git config user.email 'demo@example.com'`
Enter
Type `printf '# service\n' > README.md && git add README.md && git commit -q -m 'Initial commit'`
Enter
Type `git tag release-1.0.0`
Enter
Type `printf 'v1\n' > notes.txt && git add notes.txt && git commit -q -m 'Add release notes'`
Enter
Type `clear`
Enter
Sleep 400ms
Show

Type "tagver --tag-prefix release-"
Enter
Sleep 1.2s

Type "export TAGVER_TAGPREFIX=release- TAGVER_AUTOINCREMENT=minor"
Enter
Sleep 800ms

Type "tagver"
Enter
Sleep 1.2s

Type "tagver --auto-increment major --build-metadata ci.42"
Enter
Sleep 3s

Hide
Type `rm -rf "$CFG_DIR"`
Enter
