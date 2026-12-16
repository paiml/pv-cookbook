# 02 Model ports

One style, four image models. Each wants its prompt written differently. Two things can go wrong.

**The style gets lost.** `style-survives` checks that every anchor from recipe 01 is in every prompt. The wording may change, since `any_of` allows that. The anchor may not vanish.

**The model refuses the request, or quietly ignores part of it.** The other rules hold each model's limits.

## Where the limits come from

A limit from the vendor's own page is a **violation**. A limit found only in a secondary guide, or given by the vendor as a recommendation, is a **warning**. All pages were read on 2026-12-16.

| Model | Enforced | Warned | Source |
|---|---|---|---|
| Nano Banana 3 | Parameter names and values; no `aspect_ratio` with exact pixels; transparent output is PNG | More than 14 references (Google's page gives no number) | [Google Cloud](https://cloud.google.com/blog/topics/developers-practitioners/devs-guide-to-nano-banana-3) |
| Seedream 5.5 | 1K, 1.5K, 2K, or 921,600 to 8,294,400 pixels; 10 references; transparent output is PNG | More than 600 words | [BytePlus](https://docs.byteplus.com/docs/en/modelark/image-generation-api.md) |
| Wan 2.7 Image Pro | 5,000 characters; 9 references; 4 images, or 12 in a set; above 2K only for text to image; palette of 3 to 10 colours that sums to 100.00%, single images only | | [Alibaba Cloud](https://www.alibabacloud.com/help/en/model-studio/wan-image-generation-and-editing-api-reference) |
| MiniMax H3 Image | 6 steps; guidance 1; 16 references; no `negative_prompt`; size one way, not two | Outside 4 to 20 megapixels; sides not a multiple of 32 | [Model card](https://huggingface.co/MiniMaxAI/MiniMax-H3-Image), and [Atlas Cloud](https://www.atlascloud.ai/ja/blog/tips/minimax-h3-image-16-image-reference) for the size rule |

Guides get these wrong. One we checked said MiniMax takes no seed and Seedream makes eight images per call. The MiniMax card recommends a seed. The BytePlus page lists no such setting for Seedream 5.5.

If you call a model through a reseller, its parameter names may differ. Change `paramName` to match. Vendors change limits too, so re-read the page before you trust the table.

`color_palette` takes `ratio` as text with two decimals, such as `"25.50%"`, as Alibaba asks.
