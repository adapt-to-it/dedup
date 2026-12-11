"""deDUP: encode and decode structured data in the deDUP v1 format."""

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

def encode(obj: Value, level4: bool = True, optimal: bool = False) -> bytes:
    """Encode a value as a deDUP message with a single root.

    optimal: optimal LZ parsing with level 4, smaller output, much slower to write."""

def encode_many(objs: Sequence[Value], level4: bool = True, optimal: bool = False) -> bytes:
    """Encode several roots in one message (the legend is shared)."""

def decode(data: Buffer, max_bytes: int | None = None) -> Value:
    """Decode a message with a single root. Raises ValueError if invalid.

    max_bytes: for untrusted input. A few bytes of a compressed message can expand to
    gigabytes; with a budget the decoder raises ValueError("Limit") before the decoded data
    would take more than about max_bytes of memory. None (the default): no limit."""

def decode_many(data: Buffer, max_bytes: int | None = None) -> list[Value]:
    """Decode all the roots of a message. max_bytes: as in decode."""
