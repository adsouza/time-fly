# Rooftop kite flying

The first visible year is an art direction cutoff in CE. It approximates
documented recreational use, sometimes from one city or a literary account.
It does not date invention or imply continuous, uniform practice. The game
samples these cutoffs at existing world snapshots. For example, a 1300 cutoff
permits the 1526 snapshot and excludes 1026. Modern boundaries approximate
the regions of practice. The shared diamond sail is stylized across regions.
Seasonal festivals and temporary restrictions are outside this model.

| Area | Start CE | Evidence and interpretation |
| --- | ---: | --- |
| China | 1000 | [China Culture](https://en.chinaculture.org/library/2008-01/25/content_32159.htm) places recreational flying in the Song period. A rounded early Song date excludes earlier military accounts. |
| India | 1300 | [Sahapedia](https://www.sahapedia.org/history-kite-flying-india) describes paper kites in Namadeva’s 13th-century poetry. |
| Japan | 1656 | [Japanese Kite Paintings](https://drachenkite.com/wp-content/uploads/2011/03/JapaneseKitePaintings.pdf#page=3) dates restrictions on children flying kites in city streets. The [Japan Foundation](https://www.jpf.go.jp/e/project/culture/exhibit/traveling/kites_and_tops.html) places widespread adoption in the Edo period. |
| Thailand | 1703 | [Thai Fine Arts Department](https://www.finearts.go.th/storage/contents/file/qXZu6os6UIV0h79JXasocZTA2ZDzsbivm8XJRLMM.pdf#page=77) describes flying for entertainment during Phetracha’s reign. Use the end of the reign. |
| Bangladesh | 1740 | [The Daily Star](https://online.thedailystar.net/news/old-dhaka-gears-shakrain-4080316) gives an approximate date for Old Dhaka’s Shakrain festival. |
| Both Koreas | 1776 | [KBS](https://world.kbs.co.kr/service/contents_view.htm?board_code=&board_seq=129690&id=&lang=e&menu_cate=culture&page=80) places widespread flying in Yeongjo’s reign. Use the end of his reign across the peninsula. |
| Chile | 1800 | [Biblioteca Nacional de Chile](https://www.memoriachilena.gob.cl/602/w3-article-95072.html) describes the popularity of volantines in 18th-century urban life. |
| United Kingdom | 1801 | [Joseph Strutt’s account of English pastimes](https://original.sacred-texts.com/neu/eng/spe/spe21.htm) describes children flying paper kites. Use first publication of the book. |
| Pakistan | 1839 | [Pakistan’s intangible heritage register](https://heritage.pakistan.gov.pk/SiteImage/Misc/files/ICH%20Pakistan%20Low.pdf#page=80) associates the Lahore Basant tradition with Ranjit Singh. Use the end of his reign as an estimate. |
| Afghanistan | 1900 | [RFE/RL interview in Kabul, 2002](https://www.rferl.org/a/1101400.html) reports more than a century of flying. Rounded to the turn of the century. |

## Geography

The keys in kites.json are Natural Earth ADM0_A3 codes. Rings are closed
longitude/latitude pairs in degrees, taken from the public-domain
[Natural Earth 1:50m admin-0 countries](https://github.com/nvkelso/natural-earth-vector/blob/master/geojson/ne_50m_admin_0_countries.geojson).
For each included feature, take the first ring of every Polygon in its
geometry, treating a single Polygon as a one-element list. The selected
features have no interior rings. Check for holes before adding more regions.
