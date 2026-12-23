# Each IGC file has its own hardware key

A signature shows that nobody changed an IGC file after the flight. The secure hardware of an
Android phone can create a key that never leaves it, and Google certifies this key together with the app and
the state of the phone. Updraft creates one such key for each IGC file, signs the file with it after the
flight, and stores the certificates in the file.

## Considered options

- One key for each app installation needs fewer keys. All files of a phone then depend on the same key, and
  Google certifies it only once, with the app version and the security update of that day.
- A server that signs the files can hide a key and add a trusted time. Updraft then needs an operator and an
  internet connection after each flight.
- A secret key in the app is not possible, because the repository is public.
- Signatures during the flight show the parts of a flight that a crash cuts. A cut file can then look like a
  complete shorter flight.

## Consequences

- Updraft creates the key before the flight, because this can take about 20 s and needs the internet from
  time to time. A flight without a valid key stays unsigned.
- The key is a P-384 key in the TEE, because the StrongBox supports only P-256.
- A verifier needs only the root certificate of Google and the list of revoked keys, and no data from
  Updraft.
- Phones with an open bootloader or with factory keys cannot sign.
- The files on iOS and desktop stay unsigned.
