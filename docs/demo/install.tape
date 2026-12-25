# Recorded from a release-tag checkout (e.g. `0.1.8`) so `tagver --version` shows the released version.
Require tagver

Set Shell "bash"
Set FontSize 15
Set Width 1100
Set Height 760
Set Padding 20
Set Theme "Catppuccin Mocha"
Set TypingSpeed 1ms

Hide
Type `clear`
Enter
Sleep 300ms
Show

Type "tagver --version"
Enter
Sleep 400ms
Type "tagver --help"
Enter
Sleep 1s
Screenshot docs/user/assets/install.png
