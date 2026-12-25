Output docs/user/assets/demo.gif

Require tagver
Require git

Set Shell "bash"
Set FontSize 18
Set Width 1100
Set Height 640
Set Padding 20
Set Theme "Catppuccin Mocha"
Set TypingSpeed 35ms

Hide
Type `unset DEMO_DIR; DEMO_DIR=$(mktemp -d /tmp/tagver-demo.XXXXXX) && cd "$DEMO_DIR" || { [ -z "${DEMO_DIR:-}" ] || rm -rf "$DEMO_DIR"; exit 1; }`
Enter
Type `git init -q && git config user.name 'Demo Author' && git config user.email 'demo@example.com'`
Enter
Type `printf '# demo\n' > README.md && git add README.md && git commit -q -m 'Initial commit'`
Enter
Type `git tag 1.2.3`
Enter
Type `printf 'hello\n' > app.txt && git add app.txt && git commit -q -m 'Add app file'`
Enter
Type `clear`
Enter
Sleep 400ms
Show

Type "git log --oneline --decorate --graph -3"
Enter
Sleep 1.2s

Type "tagver"
Enter
Sleep 1.2s

Type "tagver --format json"
Enter
Sleep 2s

Type "tagver --auto-increment minor"
Enter
Sleep 3s

Hide
Type `rm -rf "$DEMO_DIR"`
Enter
