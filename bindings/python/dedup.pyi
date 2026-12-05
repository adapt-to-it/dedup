"""deDUP: codifica e decodifica di dati strutturati nel formato deDUP v1."""

import datetime
import decimal
from typing import Mapping, Sequence, Union

Value = Union[
    None,
    bool,
    int,
    float,
    str,
    bytes,
    "Sequence[Value]",
    "Mapping[str, Value]",
    datetime.datetime,
    datetime.date,
    datetime.time,
    decimal.Decimal,
]
Buffer = Union[bytes, bytearray, memoryview]

def encode(obj: Value, level4: bool = True) -> bytes:
    """Codifica un valore come messaggio deDUP con una sola radice."""

def encode_many(objs: Sequence[Value], level4: bool = True) -> bytes:
    """Codifica più radici in un solo messaggio (la legenda è condivisa)."""

def decode(data: Buffer) -> Value:
    """Decodifica un messaggio con una sola radice. ValueError se non valido."""

def decode_many(data: Buffer) -> list[Value]:
    """Decodifica tutte le radici di un messaggio."""
