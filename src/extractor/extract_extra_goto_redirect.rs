use crate::atoms::goto_info::GotoInfo;
use crate::extractor::unpack_from_challenge::unpack_from_challenge;
use crate::utils::str_utils::find_substr_quoted_simple;
use log::info;
use serde_json::Value;
use std::error::Error;
/* alternate format:
iv></div><div class="beDQP"><div class="DU0NJ SPKFmc x3SdXd sDPIC"></div></div></div><div class="FlKbCe RoKmhb"><div class="beDQP"><div class="DU0NJ SPKFmc x3SdXd J7uuUe"></div></div><div class="FcXfi"><div class="DU0NJ SPKFmc tS3P5"></div></div><div class="beDQP"><div class="DU0NJ SPKFmc x3SdXd sDPIC"></div></div></div></div></g-loading-icon><div class="BlvV4c">Verifying your request</div><div class="VIsy6c">You'll be able to continue in a few seconds. Don't refresh this page.</div><div class="Khi4Dc btku5b expUPd sjVJQd" disabled="" id="GfYR0" role="button" tabindex="0"><div class="niO4u VDgVie SlP8xc">Continue</div></div></div><script nonce="L5eMDQpdMrTpQXESm-ZHjA">(function(){var eid='';var button_id='GfYR0';var spinner_id='RXmIJc';var delayMillis=8060;var redirectUrl='/goto?url\x3dCAESagHEIkXXwQkRC7yjRU6vaHf1zBIMJjCo_Khw0XKsGGY47wftzeCPXe5UtLslxRAs9DAnRVy50mhcAHvLPjaNeNPQqOpbo5vudBH3SgaOJkqJoVNGf1r3cE6FoIunp9_wAchNDlzVGVHj0sU';var autoContinueMillis=3000;var challengeString='';var fallbackUrl='';(function(){var ea=typeof Object.create=="function"?Object.create:function(a){var b=function(){};b.prototype=a;return new b},h=typeof Object.defineProperties=="function"?Object.defineProperty:function(a,b,d){if(a==Array.prototype||a==Object.prototype)return a;a[b]=d.value;return a},fa=function(a){a=["object"==typeof globalThis&&globalThis,a,"object"==typeof window&&window,"object"==typeof self&&self,"object"==typeof global&&global];for(var b=0;b<a.length;++b){var d=a[b];if(d&&d.Math==Math)return d}throw Error("a");},z=fa(this),A=function(a,b){if(b)a:{var d=z;a=a.split(".");for(var g=0;g<a.length-1;g++){var f=a[g];if(!(f in d))break a;d=d[f]}a=a[a.length-1];g=d[a];b=b(g);b!=g&&b!=null&&h(d,a,{configurable:!0,writable:!0,value:b})}},B=function(a){var b=0;return function(){return b<a.length?{done:!1,value:a[b++]}:{done:!0}}},C=function(a){var b=typeof Symbol!="undefined"&&Symbol.iterator&&a[Symbol.iterator];if(b)return b.call(a);if(typeof a.length=="number")return{next:B(a)};throw Error("b`"+String(a));},G=function(a){if(!(a instanceof

 */

// should I just wait 3s?
pub fn extract_extra_goto_redirect_from_challenge(html: String) -> Result<Option<String>, Box<dyn Error>> {
    let fragment = scraper::Html::parse_document(&html);

    let script_selector = scraper::Selector::parse("script")?;
    for element in fragment.select(&script_selector) {
        let text = element.text().collect::<Vec<_>>().join("\n");
        if text.contains("redirectUrl=") {
            if let Some(challenge_str) = find_substr_quoted_simple(&text, "challengeString=")
                && challenge_str.string != ""
                && let Some(goto) = find_substr_quoted_simple(&text, "redirectUrl=")
                && goto.string != ""
            {
                let mut goto = goto.string.replace("\\x3d", "=");
                let result = unpack_from_challenge(
                    challenge_str.string.to_string(),
                    goto,
                );
                if result != "" {
                    return Ok(Some(result.to_string()));
                }
            }
        }
    }

    Ok(None)
}


pub fn extract_extra_goto_redirect(html: String) -> Result<Option<String>, Box<dyn Error>> {
    let fragment = scraper::Html::parse_document(&html);

    let script_selector = scraper::Selector::parse("script")?;
    for element in fragment.select(&script_selector) {
        let text = element.text().collect::<Vec<_>>().join("\n");
        if text.contains("redirectUrl=") {
            // based on following the flow, this just simply redirects, and the next hop should have a challegeString
            // but maybe not??
            // no, this goto is tied with the POW.
            if let Some(goto) = find_substr_quoted_simple(&text, "redirectUrl=") {
                if goto.string != "" {
                    let mut goto = goto.string.replace("\\x3d", "=");
                    // the following are only added when eid is not ""
                    // goto += "&pows=0";
                    // goto += "&powl=3314";
                    // info!("inferred new goto: {}", goto);
                    return Ok(Some(goto.to_string()));
                }
            }
        }
    }

    Ok(None)
}
