---
id: auto-crop-differs-per-file
status: draft
priority: medium
kind: bug
branch: bug/auto-crop-differs-per-file
---

`ConvertNext.ps1` passes no crop option to HandBrake, so HandBrake applies its
default automatic cropping, decided per input file from that file's own black
bars. Titles ripped off one disc therefore come out at slightly different
widths, and the difference is invisible until something tries to put them back
together.

Found while joining the 1997 ITV `Emma` (Kate Beckinsale), which the disc holds
as four ad-break segments of one 89 minute film. All four raw rips are
720x576. Their converted copies were not:

| File | Converted size |
| :- | :- |
| `EMMA - A2_t00.mkv` | 706x574 |
| `EMMA - A3_t01.mkv` | 710x574 |
| `EMMA - A4_t02.mkv` | 708x574 |
| `EMMA - A5_t03.mkv` | 708x574 |

`mkvmerge` will not append tracks whose dimensions differ, and there is no flag
to override it:

```
Error: The track number 0 from the file 'EMMA - A3_t01.mkv' cannot be appended
to the track number 0 from the file 'EMMA - A2_t00.mkv'. The width of the two
tracks is different: 710 and 706
```

The converted files were a dead end, so the four raws were appended instead and
the join encoded once, 32 minutes of x265 that a crop option would have saved.
Anything that arrives as several titles of one work is exposed to this: a film
split across ad breaks, a Play All that `NameEpisodes.ps1` leaves whole beside
its parts, a double bill.

The encode call is `Scripts/ConvertNext.ps1:356`. Worth settling as part of this:

- Whether to turn cropping off entirely (`--crop-mode none`, or `--crop
  0:0:0:0` on older HandBrake) or to keep cropping but hold one crop for every
  file of a folder - and if the latter, where that crop comes from.
- What the installed HandBrake accepts; `--crop-mode` is 1.6 and newer.
- Whether this is worth a flag or is simply what the pipeline should always do.
- Whether the four `EMMA - A*_t0*.mkv` files and `I:\Work\EMMA\` can go now that
  `Emma (1996).mkv` exists, and whether anything else already in the library was
  converted a title at a time and is silently in the same state.
