/** Values representable in deDUP v1. */
export type Value =
  | null
  | boolean
  | number
  | bigint
  | string
  | Uint8Array
  | Date
  | Decimal
  | Value[]
  | { [key: string]: Value }
  | Map<string, Value>;

/** Exact decimal: value = mantissa × 10^-scale. */
export interface Decimal {
  mantissa: bigint;
  scale: number;
}

export interface EncodeOptions {
  /** Typed columns and entropy coding. Default: true. */
  level4?: boolean;
  /** Optimal LZ parsing with level 4: smaller output, much slower to write. Default: false. */
  optimal?: boolean;
}

/** Browser only: loads the WebAssembly module. Must be awaited once before use. */
export default function init(input?: RequestInfo | URL | Response | BufferSource | WebAssembly.Module): Promise<unknown>;

export function encode(value: Value, opts?: EncodeOptions): Uint8Array;
export function encodeMany(values: Value[], opts?: EncodeOptions): Uint8Array;
export function decode(data: Uint8Array): Value;
export function decodeMany(data: Uint8Array): Value[];
