# rip

Rips the main feature(s) with MakeMKV into a new subfolder under `VideoRoot`,
named after the disc label. This is the Rust port of `Scripts/RipDisc.ps1`;
`dvdrip rip --help` lists the flags.

> **Not ported yet:** the cell-trim warnings and the duration cross-check (see
> [A title can arrive truncated](#a-title-can-arrive-truncated-and-used-to-do-it-quietly)).
> Until they are, `Scripts/RipDisc.ps1` is the rip to use when the output must be
> checked for truncation. `dvdrip rip` writes the same `titles.txt` and
> `rip-log.txt`, so the cell-trim lines can still be read from the log.

Disc labels are often useless (`G7_67158D1`), so name the folder yourself:

```powershell
dvdrip rip --title Kikis_Delivery_Service
```

## TV series

A folder named `<Show>_S<season>` holds a whole season, and `--index` is the
first episode number on the disc in the drive:

```powershell
dvdrip rip --title The_Crown_S01 --index 1   # disc 1 -> E01.mkv, E02.mkv
dvdrip rip --title The_Crown_S01 --index 3   # disc 2 -> E03.mkv, E04.mkv
```

With `--title` an existing folder is reused, so every disc of the season lands
in one folder; without it, a timestamp suffix keeps earlier rips intact.
`dvdrip convert` turns `The_Crown_S01\E05.mkv` into `The Crown - S01E05.mkv`,
which Plex/Jellyfin parse (see `naming::series_info`).

## Why the _rip subfolder exists

MakeMKV names its files after the disc volume label (`C1_t00.mkv`), and discs
of one season often carry the *same* label, so disc 2 would otherwise write
over disc 1. Each rip therefore lands in a `_rip` subfolder first and is moved
up afterwards (a rename, not a copy); a name already taken gets a disc
counter, `C1_d2_t00.mkv`. Nothing is overwritten, and only this disc's files
are renamed by `--index`, so unrenamed titles from an earlier disc are left
where they are. Both `_rip` and the counter are invisible to the rest of the
pipeline.

## Title order is not episode order

`--index` numbers the files in MakeMKV title order, which is *usually* episode
order — a "Play All" title or a bonus feature longer than `MinLengthSeconds`
shifts everything by one. Every rip appends the disc's title table (duration,
chapter count, source, and whether `--minlength` keeps it) to `titles.txt` in
the output folder. Check it against the renames the command prints before
converting. If `--index` was wrong, rename the files by hand: the episode
number lives in the raw file name, so `dvdrip convert` picks up the correction.
A "Play All" title that holds several episodes can be kept whole and named for
its range instead: `E01-E03.mkv`.

[NameEpisodes](NameEpisodes.md) does this by arithmetic rather than by title
order, and is the better tool once a disc is ripped.

`MinLengthSeconds` (3600 by default, in `config.toml`) drops TV episodes — a
47-minute episode is only 2820 s. Lower it to about `1200` before ripping a
series, and check `titles.txt` to see what that lets through. See
[Configuration.md](Configuration.md).

The title table is written with its own column spacing, not PowerShell's
`Format-Table`, so the layout of `titles.txt` differs from the script's. The
content is the same fields; that has not been compared on a real disc yet.

## A title can arrive truncated, and used to do it quietly

MakeMKV does not always hand over the whole title. Its default DVD opening
mode, Auto, emulates a DVD player (CellWalk) and falls back to CellTrim when a
disc's structure protection defeats that — and CellTrim drops cells:

```
Title #1 was added (4 cell(s), 0:20:26)
Cells 1-4 were removed from title start
Cells 10-13 were removed from title end
```

That title really had 13 cells. Jeeves and Wooster season 1 came off two discs
this way in November 2026: five titles holding about 40% of their episodes
each, numbered `E01`-`E05`, converted and filed in the library with nothing
flagged. Nothing downstream could see it. The durations in `titles.txt` are
read from an `info` scan that trims the same way, so they *agreed* with the
files; five uniformly truncated titles are consistent with each other, so
`NameEpisodes` had nothing to object to; and the season had five episodes,
so even the count matched.

What stands against it:

* Every rip appends MakeMKV's own output to `rip-log.txt` beside `titles.txt`.
  The dropped-cell lines are the only direct evidence a title was cut, so they
  are kept rather than scrolled past. **This is the one safeguard the Rust
  command has today.**
* `Scripts/RipDisc.ps1` ends its summary in `WARNING: this rip may be
  incomplete`, listing each title MakeMKV dropped cells from, and reads each
  ripped file's real duration back with mkvmerge. `dvdrip rip` does neither yet.
* `titles.txt` records the DVD opening mode in force, so a folder ripped under
  Auto can be told later from one ripped under CellFull.

The rip still succeeds and still exits 0 — the files are usually worth having,
and which ones are is a judgement call.

To fix a disc that trims: in the MakeMKV GUI, `Preferences -> Protection ->
DVD opening mode`, set `CellFull` (CellWalk first, then CellTrim for titles
CellWalk never reached) or plain `CellWalk`, and rip again. There is no command
line switch for it; `makemkvcon` reads the GUI's `settings.conf`. If no mode
works, back the disc up decrypted and rip from that instead:

```powershell
& $MakeMKV_Exe backup --decrypt disc:0 I:\Work\_backup_d1
& $MakeMKV_Exe mkv "file:I:\Work\_backup_d1" all I:\Work\_backup_d1_mkv
```
