# convert

Encodes any raw rip not yet converted and OCRs its subtitles. `dvdrip convert
--help` lists the flags. This is the Rust port of `Scripts/ConvertNext.ps1`,
which stays in the repo until a real raw file has been converted both ways and
the track lists compared (task `rust-convert-command`, step 5).

```powershell
dvdrip convert                          # drain the queue, then exit
dvdrip convert --watch --poll-seconds 300
dvdrip convert --only Kikis_Delivery_Service --replace-bitmap-subs
dvdrip convert --skip-subtitles         # H.265 encode only
```

Not in the Rust port yet: `--show-tool-output` (the script echoes the tools'
own output to the console; the Rust version writes it to the log only).

Scans `I:\Video` for subfolders (raw rips from MakeMKV). For every `*.mkv` in
those subfolders that hasn't been converted yet:

1. Encodes it to H.265 with HandBrakeCLI, dropped as a flat file directly in
   `I:\Video` (bitmap VobSub subtitles are copied through as-is for now).
2. OCRs each VobSub subtitle track on the RAW file via `seconv.exe` (Subtitle
   Edit's CLI, tesseract engine) to SRT.
3. Remuxes those SRTs into the H.265 output with mkvmerge, alongside the
   original bitmap subtitle tracks (nothing is dropped; see
   `-ReplaceBitmapSubs` to change that).

Raw files are never touched or deleted - clean them up manually once you've
checked the output.

## Output naming

A raw folder is normally a movie, and the output is named after the folder
(`Kiki.mkv`, or `Kiki - C1_t01.mkv` when the folder holds several files). A
folder named `<Show>_S<season>` is a TV season instead: files in it called
`E01.mkv`, `E02.mkv`, ... come out as `<Show> - S01E01.mkv`, which
Plex/Jellyfin parse. A file holding several episodes (a DVD "Play All" title)
is named for its range, `E01-E03.mkv` -> `<Show> - S01E01-E03.mkv`, which Plex
reads as all three. `RipDisc.ps1 -Title The_Crown_S01 -Index 1` is what
produces such a folder; see `Get-SeriesInfo` in `Config.ps1`.

## The .converted marker

"Already converted" is tracked with a sidecar marker file next to each raw
file: `<file>.mkv.converted`. That survives reruns and doesn't care whether a
flat output file of a similar name already exists.

There is no flag for writing one by hand any more (`-MarkDone` went in the
`simplify scripts` task). A run that finds the output file already there
marks the raw file converted and moves on, which covers the same ground; to
force it, create the `.converted` file yourself, and to redo a file, delete
both it and the output.

## Console output and the log

Between them HandBrake, seconv and mkvmerge print a few hundred lines per
file, so that goes to a log beside the raw file — `E02.mkv.log`, appended to,
one block per tool per run — and the console gets one line per step (there
used to be a `poster` line too), with the encode percentage rewriting itself
in place:

```
 Downton_Abbey_S06\E02.mkv -> Downton Abbey - S06E02.mkv
   encode  18m04s, 1,80 GB -> 0,74 GB
   subs    2 of 2 tracks OCR'd and remuxed, bitmap subs kept too
   done    I:\Video\Downton Abbey - S06E02.mkv
```

A step that fails prints the tail of the log with it. `-ShowToolOutput`
streams everything to the console as well, as earlier versions did.

## Subtitles

OCR covers the languages in `SubtitleLanguages` — the same ones HandBrake
keeps, since an SRT for a track that isn't in the output is just a slow way to
produce nothing. Each needs its Tesseract data file: with only
`eng.traineddata` and `fin.traineddata` installed, `seconv` cannot address a
Danish or Dutch track at all (it reports "No subtitle tracks matched", which
says nothing about the real cause), so the script checks for the file first
and names what's missing.

By default the OCR'd SRT tracks are added *alongside* the original bitmap
(VobSub) ones, so nothing is lost; `-ReplaceBitmapSubs` drops the bitmaps and
keeps the text.

### A track that produced nothing

`seconv` can report that it found the subtitle image, fail to read it, and
still exit 0. It did exactly that on `BARBIE_THE_PEARL_PRINCESS`: the English
track was dropped, no SRT was written, nothing was printed, and the run
finished `exit 0`. The exit code is therefore not the verdict — the file
`seconv` was supposed to write is checked too:

```
   subs    seconv exited 0 but wrote no SRT for track #7 (eng) - that track is lost
```

Every such track is counted, named in the `subs` line, written to the log with
what `seconv` did, and the run ends with a count and **exit 1**:

```
 1 subtitle track(s) were supposed to be OCR'd and are not in the output.
 The .log beside each raw file says which track, and what seconv did.
```

A failed `mkvmerge` remux counts the same way: every track that OCR'd cleanly
is lost all the same, because none of them reached the output.

The encode is not retried for it. The H.265 file is finished and good, so the
`.converted` marker is still written and the exit code is what carries the
loss. To redo the OCR, delete the output and the marker as above.

Redoing the OCR on a file that is already converted has no flag of its own
either (`-RedoSubtitles` went the same way): delete the output file and the
raw file's `.converted` marker, and the next run does the whole file again,
encode included.

## Posters

There are none. The script used to fetch a TMDb poster, write it beside the
mkv and attach it as the mkv's cover; that went in the `simplify scripts`
task, along with `FetchPosterPreview.ps1` and `FixPosters.ps1`. Plex and
Jellyfin fetch their own artwork, and Windows Explorer never read the
attachment or the sidecar jpg anyway (see
`tasks/first-frame.md` (deleted; see git history)).

Files converted before that keep the cover and the sidecar jpg they already
have. `git log` has the code if it is ever wanted back.

## Requires

- HandBrakeCLI, MKVToolNix (mkvmerge) - already in use by this pipeline
- Subtitle Edit 5.4+ with `seconv.exe` (ships as a separate CLI alongside the
  GUI install as of v5.4.0-beta5)
- Tesseract OCR on PATH (`winget install tesseract-ocr.tesseract`) - seconv's
  tesseract engine shells out to `tesseract.exe`

[InstallTools.ps1](InstallTools.md) installs the lot.
