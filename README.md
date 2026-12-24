# Physarum Lab

A free simulator of the slime mould *Physarum polycephalum*, the "blob", in Rust, built for research. The blob has no
brain: it is a network of tubes. It settles on the shortest path through a maze and, over several days, gets used to a
bridge containing salt or quinine that at first slows it down. Each mechanism starts from a published article and is
checked with numbers. The model notes say what comes from the article, what is our own choice, and what we do not
reproduce.

![Crossing time of an exposed blob divided by that of a control blob on the same day, over nine days, for salt and for
quinine: computed (bars) and published (points). Control blobs cross plain agar for the first five days. Days 1 and 2
were used to fit the model; on the predicted days the whiskers show the 15% allowed around the published value. Labels
in French.](apercus/etape-3-courbe.png)

> [!NOTE]
> **This repository is written by AI agents, under [Lydite](https://github.com/aoricloud/lydite)**, which runs coding
> agents and replays their tests. A human sets the limits and keeps the repository settings; the agents write the plans
> and the code. Each pull request that Lydite opens carries a receipt (agents, retries, cost) and the line `Reviewed and
> replayed on commit …` (or `Replayed on commit …, not reviewed` when no task of its plan was marked as needing a
> review). GitHub merges it on its own only if its head is still that commit and the checks are green on Linux and
> Windows; otherwise it waits for the human. See [#18](https://github.com/aoricloud/physarum-lab/pull/18), or
> [all of them](https://github.com/aoricloud/physarum-lab/pulls?q=is%3Apr+is%3Amerged+head%3Alydite%2F).

## What it does

- **It finds the shortest path.** Tubes that carry more flow thicken, the others thin out (Tero, Kobayashi and Nakagaki,
  2007), and the network closes in on the shortest path, as Bonifaci, Mehlhorn and Varma (2012) proved for the
  continuous model. In a maze of our own drawing, with the four route lengths published by Nakagaki, Yamada and Tóth
  (2000), it ended on the shortest route with every seed tried.
- **It links several food sources.** With a growth law close to that of Tero et al. (2010), six food sources end up
  linked by nearly the shortest tree at a low flow (too low, and the network breaks), and by a larger network with spare
  routes at a higher flow. That is the direction the article reports; we do not reach its numbers.
- **It keeps a trace.** A stimulus releases a chemical that softens the tubes and travels with the flow; where liquid
  flows, the tubes it reaches grow more (after Kramar and Alim, 2021). With one of two rules for how tubes grow, a trace
  left while the network is still forming is there 3,000 simulation steps later in 48 runs out of 50; with the other
  rule it fades. A stimulus given once the network has settled leaves nothing. This model is ours, and no published
  number is targeted.
- **It gets used to a bridge.** Day after day, real blobs cross a bridge containing salt or quinine faster, and two days
  without it bring the aversion back (Boisseau, Vogel and Dussutour, 2016; Vogel and Dussutour, 2016). The question was
  whether the absorbed substance alone, lost at the rate measured for sodium (Boussard et al., 2019), is enough to
  reproduce, day by day, the crossing time of the exposed group divided by that of the control group, which crosses
  plain agar for the first five days. In this model it is: with the blob's speed set on plain agar gel (no salt, no
  quinine) and two numbers per substance fitted on the first two days, it predicts that ratio on days 3 to 6 and on day
  9 within 10%. Before the model was first run, we wrote down that an error of up to 15% would count as a yes. The
  crossing times themselves are not reproduced: they are up to 36% off. In the salt study the real control blobs get
  faster over the days; the model's do not. We found no measurement of how fast the blob gets rid of quinine, so we
  assume the same rate. The equations are ours (other softening formulas, refitted the same way, pass the same check),
  and this part has no tubes: the blob is a patch of grid squares crawling towards the food. None of this proves that a
  real blob remembers this way.
- **The maze runs in a web page**, computed in the browser by the same code, built for WebAssembly. The page is in
  `docs/`; it is not online yet.

Next: two blobs that fuse, and whether what one has learned passes to the other.

[MODELE.md](MODELE.md) gives, stage by stage, the model, its published reference where there is one, and what that stage
does not establish.

## How it is checked

- Rust, with no dependency. The same scenario and the same seed give the same state and the same numbers, on Linux and
  on Windows.
- What counts is the simulated state and the numbers, not the pictures. In the tests that count as proof, every expected
  value has a written source: an article, a calculation, a convention of this repository, or a separate program. Results
  frozen from our own code are labelled as regressions.
- The tests of a stage are merged before its code, in a pull request of their own, once a separate agent has planted
  faults in a throwaway prototype to check that the tests catch them.
- The rules of the repository are in [AGENTS.md](AGENTS.md).

## Try it

You need [Rust](https://www.rust-lang.org/tools/install). `lancer` runs a scenario, `--graine` is the seed, `--sortie`
the output folder, which receives a fingerprint of the final state, the measures (CSV) and a picture (PNG).

```sh
# nine days of bridge crossings: seven with salt, two on plain agar
cargo run --release -- lancer scenarios/pont-sel.txt --graine 1 --sortie sortie

# the maze
cargo run --release -- lancer scenarios/labyrinthe.txt --graine 1 --sortie sortie-labyrinthe

# tests, lint and format (the checks of the web page also need Node)
cargo test && cargo clippy --all-targets -- -D warnings && cargo fmt --check
```

The model notes, the rules, the [roadmap](FEUILLE-DE-ROUTE.md) and the page are in French. Physarum Lab is the third
project built this way, after [Mycelium Lab](https://github.com/aoricloud/mycelium-lab) and
[Givre Lab](https://github.com/aoricloud/givre-lab).

## License

MIT, see [LICENSE](LICENSE).
