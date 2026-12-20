# Fuzzy Logic with Engineering Applications

An independent companion by the Reverse Distill project to Timothy J. Ross, *Fuzzy Logic with Engineering Applications*, fourth edition (Wiley, ©2017, print ISBN 9781119235866, ePub ISBN 9781119235842). Wiley's catalog lists an October 2016 release; the printed copyright is 2017. This guide uses the fourth edition instead of the requested 1995 first edition because the earlier edition's full section listing could not be verified. It does not claim correspondence with the earlier edition's numbering or pagination.

- [Chapter index](CHAPTERS.md)
- [Run the examples](examples.md)
- [Source and coverage notes](REFERENCES.md)

Study notes follow the print order by chapter and conceptual section. Page markers identify starts in the fourth edition, not invented section numbers. Worked examples and questions here are original, not solutions to the textbook exercises.

For the searchable reader, start `python3 -m http.server 8000` in this directory and open `http://localhost:8000/`. The reader needs network access for its rendering libraries. The Markdown files are also directly readable in GitHub and offline. This private repository does not enable GitHub Pages.

![Sensor-to-centroid stages](diagrams/inference.svg)

## Run the examples

See [the runnable examples](examples.md).

## Start with a lab

The paired Python and Rust programs check how thresholding a max–min relation composition gives the same result as composing the thresholded Boolean relations. A second example computes the centroid of a clipped union of two teaching rules on a fixed grid. An absent rule output is not a command of zero. Neither model is a validated controller for real equipment.
