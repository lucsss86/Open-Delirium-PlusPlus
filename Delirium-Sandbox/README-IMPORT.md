# Delirium Sandbox — Recovery

Destination for the full Godot project, **Delirium-Recovery.zip** (1,471 ZIP entries, SHA-256 `baeb33e9f044edc591d8b78bc87e6c9e121c7ad7fe5ee682663f5d4517670f2e`).

**Import status:** the local project archive has been verified against the SDK binaries but has not yet been transferred to this Git repository. This folder is not a runnable project until the archive is extracted here. The GitHub connector can write text and existing Git objects, but cannot upload the local binary archive directly.

To import, download the exact Recovery ZIP from the conversation and run the included script from the repository root:
```sh
python Delirium-Sandbox/import_recovery.py /path/to/Delirium-Recovery.zip
git add -f Delirium-Sandbox
git commit -m "Import complete Delirium Recovery Godot project"
git push origin main
```

Open `Delirium-Sandbox/project.godot` in Godot after import. The script checks the archive and all three SDK library hashes. It does not download or publish proprietary assets elsewhere. Keep the repository private; the sandbox includes user-supplied game assets. Do not redistribute them without the appropriate rights.
