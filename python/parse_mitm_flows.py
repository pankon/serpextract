from mitmproxy import http, io

from pathlib import Path

downloads = Path.home() / "Downloads"

for path in downloads.rglob("flows*"):
    if path.is_file():
        with open(path, "rb") as f:
            print("reading: ", path)
            try:
                for flow in io.FlowReader(f).stream():
                    if isinstance(flow, http.HTTPFlow):
                        if "arc_id" in flow.request.url:
                            print(flow.request.url)
                            # print(flow.request.method, flow.request.url)
                            print(flow.response.text)

                    else:
                        print("hi")
            except Exception as e:
                print("failed: ", e)