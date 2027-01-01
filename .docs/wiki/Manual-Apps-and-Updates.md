# Manual: Apps and updates

Finding, installing, opening, updating, going back and removing Form apps, on macOS, Windows and Linux. Android works differently; see [[Manual-Android]]. Deeper notes: [[Repair-and-Handoff]] and [[Organisations]].

## Where the apps come from

FormPortal reads one signed catalogue of the Form family, published beside every app's releases. It checks the catalogue's signature and each file's SHA-256 before installing anything. The apps themselves stay downloadable on their own; FormPortal is never required to run one. **View > Reload the catalogue** (F5) reads it again.

## Home

Home greets you and shows Your apps, what is new in the Form family, Updates, Demos, and "Drop a file here to find the app that opens it." **Install every released app** installs the whole family in one go; **Browse every app** opens Apps; the Request a new Form App section asks the family for an app that does not exist yet.

## Apps

**Apps** (Go > Apps) lists every Form app, Installed and Not installed, with a search ("No Form app matches that search." when nothing does). An app's page offers, as they apply:

| Action | What it does |
| --- | --- |
| **Install** (Install {version}) | Downloads the file for this computer, checks it, installs it into FormPortal's apps folder. "No file for this computer" means that release has none for your system |
| **Open** | Starts the app |
| **Update** (Update to {version}) | Installs the newer version; the one before is kept when Preferences > Apps > Keep the version before, to go back to, is on |
| **Go back to** {version} | Returns to the version kept before the last update |
| **Update when I close it** | In the app's More menu: waits until the app is closed, then updates it ("Updates to {version} when closed"); Cancel the later update undoes it |
| **Remove** | Uninstalls the app |
| **What changed** | The app's release notes |

Betas: with Preferences > Apps > Updates > Beta builds too, beta builds are offered beside the stable ones.

An app's page also has a **Benchmark** tab: its scores beside the product it stands in for and its open rivals. See [[Benchmarks]].

An app your organisation does not allow says "Not allowed by your organisation".

## Updates

**Updates** (Go > Updates) lists what has a newer version. **Update all** (or **File > Update all apps**) installs them all. With Preferences > Apps > Updates > Update apps automatically, FormPortal updates them while it is open (it has no background process); "Only apps that are not open" holds an update until the app closes. Notifications says what was updated ("Updated:", "Updated after closing:").

An app that is open while you update it: on macOS and Linux it keeps running as it is, and the new version opens next time. On Windows most apps install through their own setup program, and that program closes every copy that is open. FormPortal therefore never starts it while the app is open: **Update** and **Update all** say so and update the app when you close it, and a first install, or another version, asks you to close it first. Save and close the app when it suits you.

When a download is cut off, or a file does not arrive as the catalogue describes it, FormPortal tries again up to three times, a few seconds apart, before it says anything. A message about it means it kept failing.

## FormPortal's own updates

**File > Check for a newer FormPortal**, or Preferences > General > Version: **Check for a newer FormPortal**, then **Install and restart** ("FormPortal is up to date." when there is nothing newer).

On Linux the update is the same kind of file you installed:

| You installed | The update |
| --- | --- |
| The AppImage | Replaces the AppImage file where it is, with no password |
| The `.deb` (Debian, Ubuntu, Linux Mint) | Installs the new `.deb`. Your computer asks for your password, because the package is installed for everyone on it |
| The `.rpm` (Fedora, openSUSE) | Installs the new `.rpm`, with your password |
| The Flatpak, or a copy from somewhere else | FormPortal opens the download page; update it the way you installed it |

Your apps, settings and files stay as they are, and there is no need to uninstall anything first. If you close the password window, nothing changes and the button is still there. If the package cannot be installed, the message says why and gives the command that installs the file FormPortal already downloaded and checked.

## Check & repair

Preferences > General > Check & repair: **Check now** looks for installs whose folder is missing or broken, a lost earlier version, leftover version folders, unfinished installs and stray downloads; **Repair** fixes them ("Repaired {fixed} of {total}"). Nothing outside FormPortal's folder is touched, nothing younger than ten minutes, and nothing a running app uses.

## Where apps go

macOS `~/Library/Application Support/studio.formai.portal`, Windows `%LOCALAPPDATA%\FormPortal`, Linux `~/.local/share/formportal`, unless you choose another folder in Preferences > Catalogue > This computer (**Change folder...**). The folder may hold other things too: FormPortal deletes only the app versions it installed there, never your own folders.

## Related

[[User-Manual]] · [[Manual-Preferences]] · [[Repair-and-Handoff]]
