-- example HTTP POST script which demonstrates setting the
-- HTTP method, body, and adding a header

wrk.method = "POST"
wrk.body   = "{\"html\": \"a\", \"proxy_provider\": \"iploop\"}"
wrk.headers["Content-Type"] = "application/json"
