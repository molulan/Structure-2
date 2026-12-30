# Using the emulator

The app on the emulator holds the user's own data.

**Before** a test, back up the app's saved files outside the repo, in a folder named `~/structure-emulator-backup-<session>`, and confirm that the backup contains them. Note every setting before you change it. Never uninstall the app or clear its data. If you can't make the backup, don't run tests that write data.

**Afterwards** restore the files and settings, and confirm that every saved file is identical to the backup. Then delete your own backup, and only yours. If a file differs, keep the backup and tell the user where it is.

Only one session or subagent uses the emulator at a time.
