headers = """
Rtt: 350
Downlink: 1.55
Sec-Ch-Ua: "Not-A.Brand";v="99", "Google Chrome";v="157", "Chromium";v="157"
Sec-Ch-Ua-Mobile: ?1
Sec-Ch-Ua-Full-Version: "157.0.8103.38"
Sec-Ch-Ua-Arch: ""
Sec-Ch-Ua-Platform: "Android"
Sec-Ch-Ua-Platform-Version: "15.0.0"
Sec-Ch-Ua-Model: "Pixel 8"
Sec-Ch-Ua-Bitness: ""
Sec-Ch-Ua-Wow64: ?0
Sec-Ch-Ua-Full-Version-List: "Not-A.Brand";v="99.0.0.0", "Google Chrome";v="157.0.8103.38", "Chromium";v="157.0.8103.38"
Sec-Ch-Ua-Form-Factors: "Mobile"
Sec-Ch-Prefers-Color-Scheme: light
Upgrade-Insecure-Requests: 1
User-Agent: Mozilla/5.0 (Linux; Android 10; K) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/157.0.0.0 Mobile Safari/537.36
Accept: text/html,application/xhtml+xml,application/xml;q=0.9,image/jxl,image/avif,image/webp,image/apng,*/*;q=0.8,application/signed-exchange;v=b3;q=0.7
X-Browser-Channel: stable
X-Browser-Year: 2026
X-Browser-Validation: VYXrK9mXAThkJucu6/8aGMxX5cs=
X-Browser-Copyright: Copyright 2026 Google LLC. All Rights Reserved.
X-Client-Data: CKmdygEIlKHLAQiKoM0BCPuAlTAIz4WVMBiB/ZQw
Sec-Fetch-Site: same-origin
Sec-Fetch-Mode: navigate
Sec-Fetch-User: ?1
Sec-Fetch-Dest: document
Referer: https://www.google.com/
Accept-Encoding: gzip, deflate, br
Accept-Language: en-US,en;q=0.9
Priority: u=0, i"""

def parse_headers_to_rust(header_str):
    lines = header_str.split("\n")

    for line in lines:
        if not line:
            continue

        key, value = line.split(": ", 1)
        value = value.replace("\"", "\\\"")
        print(f'headers.insert("{key}", header::HeaderValue::from_static("{value}"));')

parse_headers_to_rust(headers)