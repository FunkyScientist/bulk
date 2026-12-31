# Privacy policy

_Last updated: 31 December 2026. Applies to the Bulk app, the `bulk` command and Bulk's helper._

**Bulk works on your PC. It doesn't upload your files, file names or usage, and it has no accounts, ads, analytics or telemetry.**

## What Bulk reads

To show what's using your disk, Bulk reads the names, folders, sizes, dates and attributes of the files on the drives it scans. Local drives are scanned automatically; network and cloud drives only when you ask.

It reads what's inside files only to find duplicates, by comparing files of the same size. File contents are never saved.

## What Bulk stores

Everything is in `%LOCALAPPDATA%\Bulk` on your PC. It isn't encrypted, and file names and paths can be personal.

| What                         | Contains                                                                                              | Kept                                                                     |
| ---------------------------- | ----------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------ |
| `snapshots`                  | File and folder names, sizes and dates for each scanned drive                                         | The latest, plus 7 dated ones per drive by default (you can change this) |
| `find-history.txt`           | Your recent `bulk find` searches                                                                      | The last 200                                                             |
| `deleted.jsonl`              | Paths deleted with `bulk delete`, so they can be restored                                             | Until you delete it                                                      |
| `helper.log`                 | Helper requests, drive letters, file counts and errors                                                | Until you delete it                                                      |
| `settings.json`, `templates` | Your settings and colour templates. Settings can include paths you've hidden from cleanup suggestions | Until you delete them                                                    |

Display preferences, such as theme and layout, are kept in `%LOCALAPPDATA%\io.github.funkyscientist.bulk`. Reports and exports are saved only where you choose.

## Deleting your data

Close Bulk and delete both folders above. **Uninstalling Bulk doesn't remove them.** You can delete individual snapshots or logs the same way.

## The elevated helper

If you allow fast mode, a helper runs with administrator rights so it can read a drive's file table and change journal directly. This means it can see file names in folders your account can't normally open, and those names can appear in Bulk and its snapshots.

The helper never changes or deletes your files. It writes only snapshots and its log, manages its own scheduled tasks, and turns on a drive's Windows change journal if it's off. It only accepts connections from your account and SYSTEM, and only from Bulk's own programs. You can say no to it, and Bulk will scan folders normally instead.

## Internet connections

Bulk itself sends nothing. These are the related cases to know about:

- **Exported HTML reports** load fonts from Google Fonts when opened, so Google sees your IP address and browser details. The report's contents aren't sent.
- **Microsoft Edge WebView2** displays the app's window. It's a Windows component covered by [Microsoft's privacy statement](https://privacy.microsoft.com/privacystatement). The installer may download it if it's missing.
- **GitHub and winget** handle downloads under their own policies.

## Changes and questions

Changes to this policy are published on this page, and its history is public. For questions, [open an issue](https://github.com/FunkyScientist/bulk/issues), but please don't include private file names or paths.
