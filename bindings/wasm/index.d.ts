/** Valori rappresentabili in deDUP v1. */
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

/** Decimale esatto: valore = mantissa × 10^-scale. */
export interface Decimal {
  mantissa: bigint;
  scale: number;
}

export interface EncodeOptions {
  /** Colonne per tipo e compressione entropica. Predefinito: true. */
  level4?: boolean;
}

/** Solo nel browser: carica il modulo WebAssembly. Va atteso una volta prima dell'uso. */
export default function init(input?: RequestInfo | URL | Response | BufferSource | WebAssembly.Module): Promise<unknown>;

export function encode(value: Value, opts?: EncodeOptions): Uint8Array;
export function encodeMany(values: Value[], opts?: EncodeOptions): Uint8Array;
export function decode(data: Uint8Array): Value;
export function decodeMany(data: Uint8Array): Value[];
