jq -n --rawfile html /home/pankon/Documents/iploop/notes/sample_dec_22_4.html \
  '{html:$html, proxy_provider: "iploop"}' > /tmp/it2.json

curl 'http://127.0.0.1:8080/resolve'   -H 'Content-Type: application/json' \
  -d @/tmp/it2.json | jq .