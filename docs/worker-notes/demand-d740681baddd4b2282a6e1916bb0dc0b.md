Attempt 2: fix the post-check finding new-root-file (.gitattributes).
The launcher does not save a new root file, so I remove it with git rm. A file in a folder cannot cover root documents.
The Windows LF criterion then stays open. It goes to the owner. The workflow calls also stay open (shared files not in the repository).
- min 1: removed .gitattributes; next: read the gate workflow checks, run the focused tests.
