// API of the playground module (pkg/dedup_playground.js, wasm-bindgen --target web).
// Format ids, in display order: "json", "msgpack", "json+gzip-6", "json+brotli-11",
// "json+zstd-3", "json+zstd-19" (only in a build with the zstd feature), "dedup-l4".

export default function init(): Promise<unknown>;

/** Ids of the formats available in this build, in display order. */
export function formats(): string[];

/** A JSON document parsed once into a tree; every format encodes from that tree. */
export class Doc {
  /** Throws an Error with the parser message if `json` is not valid JSON. */
  constructor(json: string);
  /** Size of the compact JSON (serde_json::to_vec), the 100% reference. */
  readonly jsonBytes: number;
  /** The document in format `id`. Throws on an unknown id. */
  encode(id: string): Uint8Array;
  /** Decodes `bytes` of format `id` into a tree and drops it: the operation to time. */
  decode(id: string, bytes: Uint8Array): void;
  /** True if `bytes` decode back to the same document; false on damaged bytes. Throws on an unknown id. */
  verify(id: string, bytes: Uint8Array): boolean;
  free(): void;
}
