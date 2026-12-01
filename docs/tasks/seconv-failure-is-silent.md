---
id: seconv-failure-is-silent
status: done
priority: low
kind: bug
branch: bug/seconv-failure-is-silent
---

# seconv failure is silent

Split out of [`rust-conversion.md`](rust-conversion.md) on 2026-11-29 so the
conversion ports behaviour unchanged. Fix this after
[`rust-convert-command.md`](rust-convert-command.md), in the Rust code.

Found 2026-11-28 converting `BARBIE_THE_PEARL_PRINCESS`. `seconv` reported it
had found the image, then failed, and the pipeline said nothing. From
`I:\work\BARBIE_THE_PEARL_PRINCESS\L1_t00.mkv.log`:

```
Running tesseract OCR on 1 MKV VobSub image(s) (track #7)...
 error: No subtitle tracks matched in Matroska file:
I:\Work\BARBIE_THE_PEARL_PRINCESS\L1_t00.mkv (--track-number 7)
```

The English track was dropped, no SRT was produced, and the run still finished
`exit 0` with nothing on the console — `Add-OcrSubtitles` in `ConvertNext.ps1`
does not check whether a track that was supposed to OCR produced a file.

A track that produced no SRT must appear in the summary line and set a non-zero
exit, so a disc whose subtitles matter cannot fail quietly.

On this particular disc nothing was lost: the subpicture streams are forced-only
captions, two images per language, verified byte by byte against
`J:\VIDEO_TS\VTS_04_0.IFO` (five streams, all `code_ext=9`). The bug is that the
pipeline could not tell the difference between that and a real loss.

## Result

Merged into `main` as `a1f89fd`, from `bug/seconv-failure-is-silent`, which is
deleted. That branch was stacked on `bug/rip-truncation-is-silent` for the test
harness, so it held that task's commits too; `330dd09` landed first and this
branch's own commit was applied on top of it, rather than squash-merging the
pair twice.

Implemented in PowerShell. The
note above said to fix this after
[`rust-convert-command.md`](rust-convert-command.md), in the Rust code — there
is no crate yet and a human set this `planned` now, so it landed in
`ConvertNext.ps1`. That port carries `ConvertNext.ps1` across unchanged, so it
now has this behaviour to carry too.

The hole was the exit code standing in for the verdict. `Add-OcrSubtitles`
checked `$code -ne 0`, then took the SRT **if there was one** — and if there
was not, fell through to the next track having counted nothing and said
nothing. `Get-OcrTrackVerdict` in `Config.ps1` makes the missing file a verdict
of its own:

| Verdict | Reached when |
| :- | :- |
| `failed` | seconv exited non-zero. |
| `no-srt` | seconv exited 0 and wrote no SRT. **This is the bug.** |
| `ok` | seconv exited 0 and the SRT is there. |

What changed around it:

* `no-srt` prints `seconv exited 0 but wrote no SRT for track #N (lang) - that
  track is lost`, writes the track, its language and the empty output folder to
  the per-file log, and counts.
* `Add-OcrSubtitles` returns the count instead of nothing; every early return
  returns one too.
* `ConvertNext.ps1` sums them across the run and ends with
  `N subtitle track(s) were supposed to be OCR'd and are not in the output`
  and **exit 1**. It had no `exit` statement at all before, so it always
  returned 0.
* A failed `mkvmerge` remux counts every SRT it was given, because none of them
  reached the output file — the same loss by a different route.
* The `.converted` marker is still written. The H.265 encode is finished and
  good; re-running would re-encode it for nothing, so the exit code carries the
  loss instead. `docs/ConvertNext.md` says how to redo the OCR by hand.

A two-cue forced-caption track is still `ok`, which UC-13 in
[`../UseCases.md`](../UseCases.md) requires: it is the Barbie disc's correct
result, and this fix must not turn it into a failure.

`Scripts/Test-Config.ps1` is the harness
[`rip-truncation-is-silent.md`](rip-truncation-is-silent.md) added, which is
why this branch sits on top of that one. Review that task first.

## How to review

1. `powershell -NoProfile -File .\Scripts\Test-Config.ps1` → `ran 34 check(s)`,
   `all good`, exit 0. The four new checks are under
   `--- Get-OcrTrackVerdict ---`; written test-first, watched failing with
   `The term 'Get-OcrTrackVerdict' is not recognized`.
2. `powershell -NoProfile -File .\Scripts\Test-Docs.ps1` → `all good`.
3. Read the `switch (Get-OcrTrackVerdict ...)` block in `Add-OcrSubtitles`. The
   thing to check is that `$srt` is now fetched **before** the verdict, not
   inside the success branch.
4. **Run end to end, with the real tools.** This was run, and is worth
   re-running because a stub is the only way to make seconv fail on demand.
   Copy `Scripts\*.ps1` to a scratch folder, write a `config.json` there whose
   `Seconv_Exe` points at a stub script that prints
   `Found 1 subtitle image.` and exits 0 without writing anything, whose
   `VideoRoot` is an empty scratch folder, and whose `StableSeconds` is 1. Cut a
   short raw file with a real VobSub track into it:

   ```powershell
   mkvmerge -o work\TestDisc\E01.mkv --split parts:00:00:00-00:00:40 I:\Work\Jeeves_S01\E01.mkv
   ```

   Then run that copy of `ConvertNext.ps1`. Observed, with HandBrake and
   mkvmerge doing real work:

   ```
     encode  15s, 0,03 GB -> 0,01 GB
     subs    seconv exited 0 but wrote no SRT for track #3 (fin) - that track is lost
     subs    no SRT came out of seconv - bitmap subs kept as they are
     done    ...\TestDisc.mkv

    1 subtitle track(s) were supposed to be OCR'd and are not in the output.
   ---- exit code: 1
   ```

   And with the stub writing an SRT, after deleting the marker and the output,
   the same raw file gives `1 of 1 tracks OCR'd and remuxed, bitmap subs kept
   too` and **exit code 0** — so a working OCR pass is not flagged.
5. The log line it leaves behind, from that run:
   `track #3 (fin): seconv exit 0 but no .srt in C:\...\Temp\seconv_03a0...\t3`.
6. **Not run: the Barbie disc itself**, which is what produced the original
   report. The stub reproduces its failure mode (exit 0, no file), not the disc.
