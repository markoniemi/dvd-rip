---
id: seconv-failure-is-silent
status: draft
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
