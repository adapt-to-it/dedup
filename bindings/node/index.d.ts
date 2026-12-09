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

/** Encode a value as a message with a single root. */
export function encode(value: Value, opts?: EncodeOptions): Buffer;
/** Encode several roots in one message with a shared legend. */
export function encodeMany(values: Value[], opts?: EncodeOptions): Buffer;
/** Decode a message with a single root; throws an Error if it is invalid. */
export function decode(data: Uint8Array): Value;
/** Decode all the roots of a message. */
export function decodeMany(data: Uint8Array): Value[];
