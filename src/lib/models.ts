/**
 * The model aliases `claude --model` accepts.
 *
 * These are aliases, not pinned model IDs, and that is the point: an alias always
 * resolves to the newest model in its family, so "Opus" stays true across releases.
 * The previous hardcoded list said "Claude 4 Opus" and handed you Opus 5.
 *
 * A pinned ID such as `claude-opus-5` is a snapshot and would go stale the same
 * way, so those are not listed here — they are typed into the free-text field in
 * the model picker instead.
 *
 * Descriptions are Anthropic's own, from the models overview.
 */
export interface ModelInfo {
  id: string;
  name: string;
  description: string;
  shortName: string;
}

export const MODELS: ModelInfo[] = [
  {
    id: "haiku",
    name: "Haiku",
    description: "The fastest model with near-frontier intelligence",
    shortName: "H",
  },
  {
    id: "sonnet",
    name: "Sonnet",
    description: "The best combination of speed and intelligence",
    shortName: "S",
  },
  {
    id: "opus",
    name: "Opus",
    description: "For complex agentic coding and enterprise work",
    shortName: "O",
  },
  {
    id: "fable",
    name: "Fable",
    description: "Next-generation intelligence for long-running agents",
    shortName: "F",
  },
];

/**
 * Display name for a model id.
 *
 * Returns the id itself for anything not in the list, which is what makes this
 * safe to call on stored values: the previous code did
 * `model === 'opus' ? 'Claude 4 Opus' : 'Claude 4 Sonnet'`, so an agent run on
 * Haiku, Fable or a pinned ID was labelled "Claude 4 Sonnet".
 */
export function modelDisplayName(id: string | undefined | null): string {
  if (!id) return "Unknown";
  return MODELS.find((m) => m.id === id)?.name ?? id;
}

/** Short badge label for a model id. */
export function modelShortName(id: string | undefined | null): string {
  if (!id) return "?";
  return MODELS.find((m) => m.id === id)?.shortName ?? id.slice(0, 2).toUpperCase();
}
