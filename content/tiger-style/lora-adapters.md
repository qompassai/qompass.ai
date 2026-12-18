## A small set of weights on a frozen base

The fourth place an adapter lives is on the model itself. A
LoRA adapter — from Low-Rank Adaptation, Hu et al. — is a small
set of trainable weights that ride on a much larger base model
whose weights are **frozen**: never updated, never fine-tuned,
loaded exactly as published. The paper's mechanism is to inject
trainable rank-decomposition matrices into the model's layers
while the pre-trained weights stay fixed; at work time the
adapter steers the frozen model's behaviour for the task or
domain it was trained on.

Three properties follow from the placement, and they are why
the adapter is drawn on the model and not beside it:

- **The base never changes.** Whatever the adapter makes the
  model do, removing the adapter returns the base model exactly.
- **Adapters are swappable.** One frozen base can carry many
  adapters — one per task or domain — and swapping the adapter,
  never the model, changes how the same model works.
- **The adapter is small.** The trained artefact is a fraction
  of the base's size, which is what makes carrying many of them
  practical at all.

## Our practice, labelled

The estate trains and admits adapters of exactly this kind, and
the Adapters chapter in this section is the Tiger Style for that
work: provenance pinned before training, datasets frozen by
hash, identity settled by a pre-registered measured bar. This
chapter is the underlying fact — what a LoRA adapter is and
where it sits. The chapter it informs is ours; the mechanism is
the paper's.
