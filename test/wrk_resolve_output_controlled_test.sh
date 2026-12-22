jq -n --rawfile html /home/pankon/Documents/iploop/notes/sample_dec_22_4.html \
  '{html:$html, proxy_provider: "iploop"}' > /tmp/it2.json

wrk -t 4 -c 100 -d 20s 'http://127.0.0.1:8337/resolve'   -H 'Content-Type: application/json' \
  --body-file /tmp/it2.json