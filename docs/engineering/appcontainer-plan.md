# AppContainer

**Status 2026-12-27: plan, agreed with control-plane, nothing built. Windows 11 is measured (winref run 20261227-142410-xHaD9r).**
Owner: rpi-bringup.

An AppContainer is a process whose token names a *package* and a list of *capabilities*. The access
check asks a second question for it: besides the user, is the package, or one of its capabilities,
allowed too? Vibeos has no such tokens. `AppContainerRegisterSid` answers ERROR_NOT_SUPPORTED, and
stays that way until the last step here.

## Who needs it

Chrome, for its network service. Without an AppContainer Chrome logs sandbox error 44
(`SBOX_ERROR_CREATE_APPCONTAINER`) and starts that service without a sandbox
(run 20261227-092835-sh4FkJ: `NetworkSandboxState` 1, then 4).

- Chromium's own default is off (`kNetworkServiceSandbox`, sandbox/policy/features.cc); its field trial
  configuration for Windows (`NetworkServiceSandboxWindows`) turns it on, and in our run it was on.
- Renderers don't use an AppContainer: `kRendererAppContainer` is off by default. Theirs is the restricted
  token, which exists here.
- On ARM64 Chromium doesn't use the network sandbox (`IsNetworkSandboxSupported`), so this is about amd64.

(Read in Chromium's main branch, not at the tag of the build that we run.)

## What Chrome calls, in order

| Step | Call | Here today |
|---|---|---|
| Package SID from the name | `DeriveAppContainerSidFromAppContainerName` | works, measured |
| Registration | kernelbase `AppContainerRegisterSid`; `…UnregisterSid`, `…LookupMoniker`, `…FreeMemory` | refuses; three stubs |
| Folder `%LOCALAPPDATA%\Packages\<name>\AC` | low label and an entry for the package, read back | unchecked |
| Token for start-up | kernelbase `CreateAppContainerToken`, then duplicate it and set its DACL | missing |
| Process | `PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES` and `…_ALL_APPLICATION_PACKAGES_POLICY` (opt out) | the first is accepted in a list; that it reaches the kernel is unchecked |
| Data folders | an entry for one named capability | unchecked |

The network service gets the capabilities internetClient, privateNetworkClientServer,
enterpriseAuthentication and some named `lpac…` ones, and opts out of "all application packages"
(a *less privileged* AppContainer).

## Can wait

`CreateAppContainerProfile` and the other userenv calls, package identity, Store applications, firewall
rules by capability, `GetAppContainerNamedObjectPath`, brokers. Each stays an honest "not supported".

## What Windows 11 does

Measured with `~/vibeos-rust-staging/logon/winref-appcontainer/ac.c` (output1.txt beside it), as an elevated
administrator. The descriptors all have the user as owner; the rights are a file's.

**The token** made from an ordinary one, by `CreateAppContainerToken` and by the process attribute alike:

- the same user and groups, with the same attributes: Administrators stays enabled;
- integrity Low; of 24 privileges two are left, SeChangeNotify (enabled) and SeIncreaseWorkingSet (disabled);
- no restricted SIDs, and TokenHasRestrictions says 0;
- the default DACL is the old one plus an entry with all access for the package;
- capabilities have the attribute 4 (enabled); TokenIsAppContainer 1, a number (41), the package's SID.
- Class 46 (less privileged) answers error 87 for every token, also for a less privileged one: how that is
  marked isn't shown by these classes. Still to be looked up (a security attribute of the token?).

**The access check.** A right is granted when the ordinary check grants it *and* an allowing entry for the package,
one of its capabilities or "all packages" (S-1-15-2-1, S-1-15-2-2) holds it. Beyond that:

| Case | Answer |
|---|---|
| Entries only for the user, for everyone, or for another package or a capability it lacks | refused, all five requests |
| No DACL at all | refused; an ordinary token gets everything |
| Empty DACL | refused, the owner's READ_CONTROL and WRITE_DAC too |
| Package allowed, user not | the owner's READ_CONTROL and WRITE_DAC only, as for an ordinary token |
| User all, package read | exactly read: the owner's WRITE_DAC goes too |
| Read by capability, write by package | both: the entries add up |
| The package **denied**, "all packages" allowed | allowed: a denying entry for the package has no effect |
| "All packages" denied, the package allowed | allowed, likewise |
| Low token, object labelled Medium (also no-read-up), package allowed | allowed, writing too |
| The same, labelled High | read and execute only |

A less privileged container differs in one thing: S-1-15-2-1 doesn't count for it, S-1-15-2-2 does.
Ordinary tokens are not affected by any of these entries.

**The process.**

- Its package must be registered, or CreateProcess fails with error 2; `CreateAppContainerToken` works without. Registering
  again: 0x800700B7.
- TEMP is `%LOCALAPPDATA%\Packages\<name>\AC\Temp`. Registering doesn't create the folder (error 3): Chrome makes it.
- Events in `Local\` and `Global\` can both be created, but the parent's `Local\` event is refused (5), as is
  the parent process.
- A container reads System32, win.ini, HKLM and HKCU\Software, can't write HKCU\Software (5), and has Winsock.
- A less privileged one reads the two files, but neither key (5), and Winsock doesn't start (10107). So the
  capabilities that Chrome names (registry, identity, cryptography) decide what its service can use.

Still to be measured, before step 2:

- an ordinary user's container (Chrome normally runs as one);
- how the less privileged kind is marked: the token's security attributes, where `WIN://NOALLAPPPKG` is expected;
- a restricted token that is a container too; impersonating with a container's token; a container's child process;
  object type lists; what NtSetInformationToken, NtFilterToken and NtDuplicateToken do to the package and capabilities.

RPC, services and Chrome's named capabilities belong to step 6.

## The access check

`SepAccessCheckWorker` (se-rust accesschk.rs) is on the path of every open. It already has a second pass of this
shape for restricted tokens, whose result is intersected with the first. The container's pass goes next to
it: package and capability entries count only there, and the user's entries only in the first. It isn't the
restricted pass with other SIDs, though: denying entries don't count, a missing DACL grants nothing, the owner's own
rights must be granted by the second pass as well once it finds an entry, and a container is held to Medium
integrity, not Low, where an entry for it allows the access.

**Ordinary tokens must get the same answers as before:**

- One flag of the token decides whether the pass runs. Without it, no other line of the check changes.
- Before the first change, a host test records the answers of today's check for a table of descriptors, tokens and
  requests (ordinary, administrator, restricted, low integrity; the table of point 2 included). After the change
  they must be identical, byte for byte.
- In the guest `ilprobe`, `tokprobe` and `tokenrights` stay as they are and pass.
- The cost: the time of an open for an ordinary token, before and after. The limit, set beforehand: the difference is
  within the spread of repeated runs of the unchanged system.

**The table of tests** holds the measured cases and these: impersonation with a container's token, a restricted token that
is also a container (both passes count), a child process (it stays in the container), a kernel-mode caller,
MAXIMUM_ALLOWED, object type lists, an ordinary user's container.

## Steps

Each lands alone; until the last one nothing says that AppContainers work.

1. **The host test** with today's answers, and the measured table beside it. No change of behaviour.
2. **The token and the access check, in one request.** `NtCreateLowBoxToken` stays "not supported" until both are
   there: a token that calls itself a container must also be checked as one.
   - The token: package SID, capabilities and flag; the information classes 29–32 and the mark of the less
     privileged kind. TOKEN's layout is shared with C, so where they are kept is to be decided here.
   - NtSetInformationToken can't change them; duplicating keeps them, filtering keeps or narrows them. Each has a test.
   - The access check, with the table of tests above.
3. **Counting.** What Chrome's network service opens, and what refuses it. The list goes to control-plane before any of the
   system's descriptors changes.
4. **Objects.** Labels and default DACL of what such a process makes; its own folder for named objects.
5. **Starting a process**: the two attributes, TEMP and LOCALAPPDATA, what a loader needs to open.
6. **The rest of the system**: files, registry, sockets and RPC answer such a process as measured. Each new entry in a
   descriptor names what Windows 11 has at the same place; where that isn't known, the object stays closed.
7. **The registration**: the four kernelbase calls and `CreateAppContainerToken`. Then Chrome: no error 44, state 1
   only, and the network service's own token shows the package. Five runs, one page over the network in each.

The largest unknown is step 6, for which step 3 counts: which of the system's files, keys and services Chrome's service opens, and what
their descriptors must hold. It decides how large this is.
