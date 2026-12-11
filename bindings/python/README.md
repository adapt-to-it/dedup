# dedup-format (Python)

Python binding for deDUP, a binary format for transferring structured data.
Keys, object shapes and repeated values are written only once in a legend;
level 4 adds typed columns and entropy coding.

```python
import dedup

data = dedup.encode({"users": [{"id": 1, "name": "Ada"}, {"id": 2, "name": "Lin"}]})
assert dedup.decode(data)["users"][1]["name"] == "Lin"

# several roots, one shared legend
blob = dedup.encode_many([{"a": 1}, {"a": 2}])
assert dedup.decode_many(blob) == [{"a": 1}, {"a": 2}]
```

| deDUP | Python |
|---|---|
| null, bool, int (64 bit), float | `None`, `bool`, `int`, `float` |
| string, bytes | `str`, `bytes` |
| list, map (string keys) | `list` (also `tuple` on input), `dict` |
| instant, instant with time zone, date, time | `datetime` (with time zone), `date`, `time` |
| decimal | `decimal.Decimal` |

Errors: `TypeError` for types that cannot be represented, `OverflowError` for integers beyond 64 bits,
`ValueError` for invalid messages.

Untrusted input: a few bytes of a valid message can expand to gigabytes. Pass a budget, for
example `dedup.decode(data, max_bytes=64 << 20)`: the decoder raises `ValueError("Limit")` before
the decoded data would take more than about that much memory. Without `max_bytes` there is no limit.

Format: version 1. Specification and conformance vectors are in the project repository.
