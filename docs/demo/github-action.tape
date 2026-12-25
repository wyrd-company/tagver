Require tagver
Require git

Set Shell "bash"
Set FontSize 16
Set Width 1100
Set Height 520
Set Padding 20
Set Theme "Catppuccin Mocha"
Set TypingSpeed 1ms

Hide
Type `unset GA_DIR; GA_DIR=$(mktemp -d /tmp/tagver-ga.XXXXXX) && cd "$GA_DIR" || { [ -z "${GA_DIR:-}" ] || rm -rf "$GA_DIR"; exit 1; }`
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

Type "git log --oneline --decorate -2"
Enter
Sleep 300ms
Type "tagver --tag-prefix release- --auto-increment minor --minimum-major-minor 1.0 --build-metadata ci --format json"
Enter
Sleep 1.2s
Screenshot docs/user/assets/github-action.png

Hide
Type `rm -rf "$GA_DIR"`
Enter
