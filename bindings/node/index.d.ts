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

/** Codifica un valore come messaggio con una sola radice. */
export function encode(value: Value, opts?: EncodeOptions): Buffer;
/** Codifica più radici in un messaggio con una legenda condivisa. */
export function encodeMany(values: Value[], opts?: EncodeOptions): Buffer;
/** Decodifica un messaggio con una sola radice; lancia un Error se non è valido. */
export function decode(data: Uint8Array): Value;
/** Decodifica tutte le radici di un messaggio. */
export function decodeMany(data: Uint8Array): Value[];
