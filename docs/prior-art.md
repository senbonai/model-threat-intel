# Prior art and credits

## The Orca AI Incident Archive

The shape of this archive follows the Orca AI Incident Archive, published by Continuum AI at github.com/Continuum-AI-Corp/Orca-AI-Incident-Archive under CC BY 4.0. We took these ideas from it:

- One Markdown file per record, in month folders, with a primary source for each claim.
- Labels rather than deletions. A widely repeated claim stays findable beside its rebuttal.
- Corrections recorded inside the record and dated.
- Generated outputs checked against the records, so nobody hand edits a derived file.
- A formula safe CSV export, and a content check that refuses payloads.

We did not copy any of its records. The seed records come from our own list of malicious models, and each one cites its own public sources.

Our archive is narrower than Orca's. It covers model files, runner holes and model supply chain incidents, and each record maps to a category of our own (`taxonomy/categories.toml`).

## Vendor names

The category file lists the names that other vendors and projects publish for the same classes of threat, so a reader can match a name they already know to a category. Each name is taken from that vendor's own publication. Those projects are JFrog, Protect AI (ModelScan and its earlier product names), picklescan, Trail of Bits (fickling), HiddenLayer, Hugging Face, ReversingLabs, Malspark (gguf-radar), Cisco AI Defense and Pillar Security. The names only show where a category sits. This archive does not compare the tools behind them.

## Formats and standards

- TOML for record headers, parsed with the `toml` crate.
- Records follow the Markdown and TOML conventions described in `docs/schema.md`.
