jq -n --rawfile html /home/pankon/Documents/iploop/notes/sample_dec_22_4.html '{html: $html}' > /tmp/it3.json
python3 make_wrk_post.py /tmp/it3.json > /tmp/wrk.lua

wrk -t32 -c100 -d30s -s /tmp/wrk.lua http://localhost:8337/resolve
