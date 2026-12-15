#!/usr/bin/env python3
"""Inventory Java request-manager methods without inferring Rust parity."""
import sys
from pathlib import Path

from group5_methods import methods

CLASSES = (
    "StandardRequestManager", "RequestHandler", "ResolverHandler",
    "ProviderHandler", "IRequestResolver", "RequestState",
)


def render(root):
    rows = []
    for name in CLASSES:
        files = list(root.rglob(name + ".java"))
        if len(files) != 1:
            raise ValueError(f"{name}: expected one Java source, found {len(files)}")
        for method in methods(files[0]):
            if name == "RequestState":
                status = "Частично: порядок состояний есть в модели; NBT/runtime не проверены"
            elif (name, method) in {
                ("RequestHandler", "isAssigned"),
                ("ResolverHandler", "getResolver"),
                ("ResolverHandler", "getResolverForRequest"),
                ("StandardRequestManager", "getResolverForRequest"),
            }:
                status = "Частично: поиск в Java NBT с UUID; объектная семантика и runtime не завершены"
            else:
                status = "TODO(Port): семантика и runtime-интеграция не подтверждены"
            rows.append(f"| `{name}` | `{method}` | {status} |")
    return "\n".join([
        "# Система запросов: статусы Java-методов",
        "",
        "Перечень непосредственных методов; частичные порты и совпадения имён не означают совместимость.",
        "",
        "| Класс | Метод | Статус |",
        "|---|---|---|",
        *rows,
        "",
        f"Методов: {len(rows)}.",
        "",
    ])


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit("usage: group5_request_methods.py JAVA_SOURCE_ROOT")
    print(render(Path(sys.argv[1])), end="")
