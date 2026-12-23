IGC-XUP.DLL
===========

This DLL checks the signed IGC files of Updraft. IGC Shell and other 32-bit
programs for Windows can use it. It needs Windows 10 or later.

Installation
------------

Copy IGC-XUP.DLL into the folder with the DLLs of the other manufacturers. For
IGC Shell, this is the folder of IGCshell.exe. Then start the program again. In
IGC Shell, select "Updraft" from the list of flight recorders.

When a file is not valid, IGC Shell shows the reason.

Revoked keys
------------

Google can revoke the keys of a phone, for example because they leaked. A file
with such a key is not valid. The DLL contains Google's list of revoked keys.

You can use a newer list without a new DLL:

1. Open https://android.googleapis.com/attestation/status in a browser.
2. Save the page with the name IGC-XUP-revoked-keys.json in the folder of
   IGC-XUP.DLL.

Follow these rules for this file:

- The file replaces the list in the DLL completely. Update or remove the file
  with each new version of the DLL. An old file can hide a newer list.
- When the DLL cannot read the file, no IGC file is valid.
- The DLL ignores a file with another name. Windows can hide the end of a name,
  so make sure that the name does not end with ".json.txt".
