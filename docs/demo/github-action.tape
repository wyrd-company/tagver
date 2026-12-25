Output docs/user/assets/github-action.gif

Require tagver
Require git
Require python3

Set Shell "bash"
Set FontSize 16
Set Width 1100
Set Height 560
Set Padding 20
Set Theme "Catppuccin Mocha"
Set TypingSpeed 30ms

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
Type `cat <<'PY' > parse_outputs.py`
Enter
Type `import json, sys`
Enter
Type `d = json.load(sys.stdin)`
Enter
Type `print(f"version={d['version']}")`
Enter
Type `print(f"major={d['major']}")`
Enter
Type `print(f"minor={d['minor']}")`
Enter
Type `print(f"patch={d['patch']}")`
Enter
Type `print(f"pre-release={'.'.join(str(p) for p in d['pre_release'])}")`
Enter
Type `print(f"build-metadata={d['build_metadata'] or ''}")`
Enter
Type `PY`
Enter
Type `clear`
Enter
Sleep 400ms
Show

Type "git log --oneline --decorate -2"
Enter
Sleep 1s

Type "tagver --tag-prefix release- --auto-increment minor --minimum-major-minor 1.0 --build-metadata ci --format json"
Enter
Sleep 1.8s

Type "tagver --tag-prefix release- --auto-increment minor --minimum-major-minor 1.0 --build-metadata ci --format json | python3 parse_outputs.py"
Enter
Sleep 3.5s

Hide
Type `rm -rf "$GA_DIR"`
Enter
