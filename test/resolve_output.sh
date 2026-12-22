jq -n --rawfile html /tmp/it2.html \
  '{html:$html, proxy_provider: "iploop"}' > /tmp/it2.json

curl 'http://127.0.0.1:8337/resolve'   -H 'Content-Type: application/json' \
  -d @/tmp/it2.json | jq .