import sys
import json
import html

print("wrk.method = \"POST\"")
print("wrk.headers[\"Content-Type\"] = \"application/json\"")
with open(sys.argv[1]) as fp:
    data = json.load(fp)
    data["html"] = html.escape(data["html"])
    print("wrk.body = \"" + json.dumps(data) + "\"")
