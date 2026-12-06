# HashVault Monero wallet API

This reference uses the supplied `api.md` request examples and annotations as its primary source. The capture stays outside Git. Requests 1 and 2 provide annotated wallet responses. Request 3 includes one daily chart point and ends mid-response. Its “Extra” section supplies additional request URLs.

[Official HashVault Monero API documentation](https://hashvault.pro/monero/api)

## M03 fixture capture

The user requested a fresh request for demo data. On 2026-12-06 at 05:55:15 UTC, the capture used the supplied wallet for `GET /wallet/{address}/stats?workers=true&chart=false` and received HTTP 200. The [embedded fixture](src/data/fixtures/hashvault-wallet.json) keeps the displayed values and worker flags from that response. Its names are fixture-local aliases. The raw response and address stay outside the repository. The fixture is a single snapshot, and the app reads it offline. The worker replay is simulated and labelled in the UI.

## M04 chart capture

On 2026-12-06 at 06:12 UTC the three chart queries below returned HTTP 200 for the supplied wallet. The [embedded chart fixture](src/data/fixtures/hashvault-charts.json) contains the per-range samples as `[ts, ch, sh]` and the capture timestamp. The app loads those samples offline. Overview labels the wallet summary and chart with their respective capture times.

## Wallet statistics requests

Use the base URL `https://api.hashvault.pro/v3/monero` and the path `GET /wallet/{address}/stats`. The wallet address is a path parameter. These are the exact query combinations in the supplied notes.

| Query | Result described in the notes | Evidence |
| --- | --- | --- |
| `?chart=false` | Wallet `collective`, `solo`, `revenue`, and `banned`. | Request 1 response. |
| `?workers=true&chart=false` | Wallet data plus `collectiveWorkers` and `soloWorkers`. | Request 2 response. |
| `?workers=true&poolType=false` | Wallet and worker data plus a daily `chart`. | Request 3 response excerpt. |
| `?poolType=false` | Wallet data plus a daily `chart`. | M04 returned 2,880 points at 30-second spacing. |
| `?poolType=false&period=weekly` | Weekly chart request. | M04 returned 1,009 points at 10-minute spacing. |
| `?poolType=false&period=monthly` | Monthly chart request. | M04 returned 1,441 points at 30-minute spacing. |

`workers=true` includes worker arrays and `chart=false` suppresses the chart in the observed calls. Requests for charts use `poolType=false`. Its independent semantics and other values are unverified. The notes cover daily requests without `period` and the listed weekly and monthly variants. Other parameter combinations, response rules for errors, and rate limits are unverified.

## Collective, solo, and worker statistics

Top-level `collective` and `solo` are wallet objects for the two modes. `collectiveWorkers` and `soloWorkers` are separate arrays present in the worker-enabled examples. The examples show three collective workers and an empty solo array where workers were requested. No populated solo worker appears in the source. `banned` is `null` in the samples. Its non-null shape and meaning remain unverified.

| JSON field | Observed type and meaning | Observed scope |
| --- | --- | --- |
| `hashRate` | Integer hashrate in H/s. Divide by 1,000 to display kH/s. | Wallet, worker |
| `avg1hashRate`, `avg3hashRate`, `avg6hashRate`, `avg24hashRate` | Integer H/s averages over 1, 3, 6, and 24 hours. | Wallet, worker |
| `shareRate` | Integer rate annotated as shares per 30 seconds. Divide by 30 for shares per second when using that annotation. | Wallet, worker |
| `lastShare` | Integer timestamp. The sample magnitudes and their timing are consistent with Unix milliseconds. The inactive solo sample uses `0`. | Wallet, worker |
| `roundHashes`, `totalHashes` | Integer counts of hashes for the current round and total submitted hashes, respectively, per the notes. Values exceed 32-bit ranges. | Wallet, worker |
| `validShares`, `invalidShares`, `staleShares` | Integer share counters for their respective categories. | Wallet, worker |
| `foundBlocks` | Integer block count. | Wallet |
| `currentEffort` | Number, with fractional values in the sample. The calculation and scale are unverified. | Wallet, worker |
| `name` | String worker name. | Worker |
| `lastHeartBeat` | Integer timestamp, consistent with Unix milliseconds. | Worker |
| `activeMiners` | Integer active-miner count reported by the provider. | Worker |
| `offline` | Boolean provider-reported worker state. | Worker |

The wallet counters describe provider activity. Their reset behaviour and the coverage of the worker list require verification before deriving windowed counts. In Request 2, the three worker `validShares` values sum to 142,418 while the wallet `collective.validShares` is 242,501. One worker shows `offline: true`, `activeMiners: 0`, and `hashRate: 675` H/s. Preserve the independent state and rate. The wallet collective `hashRate` in the three samples ranges from 9,097 to 10,358 H/s.


### Reported worker membership

The user observes that HashVault continues to return an offline worker for about ten minutes before omitting it. Treat this as an observation of provider behaviour. The UI replaces a mode's current roster on each complete successful response, keeps returned workers even when marked offline, and removes omitted workers when the next complete response arrives. An empty array is an empty roster. A missing or incomplete worker section leaves the current roster uncertain.

The wallet chart covers wallet hashrate by mode. The Worker History view uses local observations, including stored observations for workers omitted from the current response.

A shortened Request 2 worker example uses an anonymised name.

~~~json
{
  "name": "worker-c",
  "hashRate": 675,
  "avg1hashRate": 1623,
  "shareRate": 0,
  "lastShare": 1796529210727,
  "lastHeartBeat": 1796529210727,
  "activeMiners": 0,
  "offline": true
}
~~~

## Revenue and balances

The amounts in the primary XMR fields are integer atomic units. One XMR equals 10¹² atomic units. Preserve integer amounts through calculation and use decimal conversion for display. In Request 2, `confirmedBalance: 2184694089` is 0.002184694089 XMR, and `payoutThreshold: 5000000000` is 0.005 XMR.

| Path under `revenue` | Evidence |
| --- | --- |
| `totalPaid`, `dailyPaid` | Total paid and paid over the daily window, respectively, in XMR atomic units. The notes describe the latter as last 24 hours. |
| `dailyCredited` | XMR atomic units credited over the daily window. Credit and payment are separate measures. The precise window boundary is unverified. |
| `confirmedBalance`, `payoutThreshold` | Confirmed balance and current payout threshold in XMR atomic units. |
| `lastWithdrawal` | Integer last withdrawal timestamp consistent with Unix milliseconds. |
| `totalPaymentsSent`, `totalRewardsCredited` | Integer payment and reward-credit counts. |
| `unconfirmedBalance.collective`, `unconfirmedBalance.solo` | Each contains an integer `total` and a `detail` map to integer atomic amounts. The sample keys are decimal strings. Their meaning is unverified. |
| `auxTotalPaymentsSent` | Integer auxiliary payment count. The auxiliary asset is unverified. |
| `auxTotalPaid`, `auxDailyPaid`, `auxDailyCredited`, `auxConfirmedBalance` | Auxiliary integer amounts. Units and conversion are unverified. |
| `auxUnconfirmedBalance.collective`, `auxUnconfirmedBalance.solo` | Each contains `total` and `detail`, with zero totals and empty maps observed. Asset, conversion, and nonempty details are unverified. |

This shortened Request 2 revenue example preserves the container shapes and the primary balance breakdown.

~~~json
{
  "revenue": {
    "unconfirmedBalance": {
      "collective": {
        "total": 36136546,
        "detail": {
          "3821677": 10046303,
          "3821697": 9068160,
          "3821701": 8517013,
          "3821702": 8505070
        }
      },
      "solo": { "total": 0, "detail": {} }
    },
    "auxUnconfirmedBalance": {
      "collective": { "total": 0, "detail": {} },
      "solo": { "total": 0, "detail": {} }
    }
  }
}
~~~

## Historical hashrate

`chart` is a wallet-level array. The M04 responses use Unix milliseconds for `ts`, collective H/s for `ch`, and solo H/s for `sh`. The daily response returned points in descending order. The weekly and monthly responses used ascending order. Each had the uniform spacing listed above. The demo sorts a copy for plotting and preserves zero values. Production cadence, gap behaviour, and request limits remain open.

Label this data as wallet API history. Charts built from samples taken by the application have their own scope and time range.

## Data availability for UI design

| Source | Examples and constraints |
| --- | --- |
| Direct API data | Wallet and worker hashrates and averages, provider worker flags, share counters and rates, payout threshold, balances, daily amounts, and wallet chart points. |
| Derived data | H/s and XMR display conversions, relative last-share age from a known timestamp, and payout progress from confirmed balance and a positive threshold. Share ratios require a defined denominator and comparable counters. |
| Locally tracked data | App session duration, last successful refresh age, locally observed request latency, session peak, session charts, and recorded per-worker hashrate and state. Session share deltas need a known baseline, comparable counters, and reset handling. |
| External data | Hardware temperatures and power require miner or host telemetry. Fiat equivalents require an exchange-rate source. |
| Unverified in these responses | Detailed payments or per-share activity, pool and network statistics, per-worker chart history, worker uptime and disconnect rules, and a multi-day earnings series. These need separate evidence or clearly specified local calculation. |

During UI development, represent these distinctions through simulation. Use the request and response examples to guide the model and reserve live API calls and persistent mining-data collection for the approved backend phase.
