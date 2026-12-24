"""One bounded request/process; UTF-8 JSON over stdin/stdout; no paths or network."""
import json
import platform
import sys

PROTOCOL = 1
MAX_REQUEST = 8 * 1024 * 1024
MAX_RESPONSE = 24 * 1024 * 1024
OPERATIONS = ["ping", "render_letter", "aggregate"]
if __package__:
    from .reporting import render
    from .analytics import aggregate
else:
    from reporting import render
    from analytics import aggregate


def unique_object(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError("duplicate key")
        result[key] = value
    return result


def dispatch(raw):
    try:
        if len(raw) > MAX_REQUEST:
            raise ValueError("oversize")
        request = json.loads(raw.decode("utf-8"), object_pairs_hook=unique_object)
        if not isinstance(request, dict) or type(request.get("protocol")) is not int or request["protocol"] != PROTOCOL:
            raise ValueError("schema")
        operation = request.get("operation")
        keys = {"protocol", "operation"}
        if operation == "ping" and set(request) == keys:
            return {"protocol": PROTOCOL, "ok": True, "engine": "auditos-engine",
                    "python": platform.python_version(), "operations": OPERATIONS}
        if operation == "render_letter" and set(request) == keys | {"paragraphs", "cabinet"}:
            result = render(request["paragraphs"], request["cabinet"])
        elif operation == "aggregate" and set(request) == keys | {"rows"}:
            result = aggregate(request["rows"])
        else:
            raise ValueError("operation")
        return {"protocol": PROTOCOL, "ok": True, "result": result}
    except (ValueError, UnicodeError, RecursionError):
        return {"protocol": PROTOCOL, "ok": False, "error": "ENGINE_REQUEST_INVALID"}
    except Exception:
        # Never return stack traces or source data.
        return {"protocol": PROTOCOL, "ok": False, "error": "ENGINE_OPERATION_FAILED"}


def main():
    if len(sys.argv) != 1:
        return 2
    response = dispatch(sys.stdin.buffer.read(MAX_REQUEST + 1))
    data = json.dumps(response, ensure_ascii=True, separators=(",", ":")).encode("ascii")
    if len(data) > MAX_RESPONSE:
        response = {"protocol": PROTOCOL, "ok": False, "error": "ENGINE_RESPONSE_TOO_LARGE"}
        data = json.dumps(response).encode("ascii")
    sys.stdout.buffer.write(data)
    sys.stdout.buffer.flush()
    return 0 if response["ok"] else 2


if __name__ == "__main__":
    sys.exit(main())
