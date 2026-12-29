# Tank training grounds

[tank_grounds.json](tank_grounds.json) lists the grounds where tanks drive, and
`timefly_core::transport::tanks` reads it. Tanks appear from the 1929 stop on, and nobody fires.

A ground has:

* `course`: a closed circuit over it, as latitudes and longitudes in the order they are driven. The
  game rounds its corners off and paints it as churned dirt.
* `tanks`: a column of `count` tanks of one `class`, one behind another at `speed_ms`, in every
  calendar year from `from` to `until` (or to the Present). Two columns at one ground start half a
  lap apart and must go equally fast.
* `paint` and `pattern`: the first colour covers the tank; `patches` lays the others over it, and
  `bands` lays the second over it in slanting stripes.

A region exists only at a slider stop, so the table holds the tanks of 1929, 1950, 1974, 1991 and
the Present alone. `from` and `until` bound the type's time as the country's main tank there, not a
unit's exact dates.

## Sources

The type is documented at the ground itself:

* **Bovington**, Dorset, where Britain has trained tank crews
  [since 1916](https://en.wikipedia.org/wiki/Bovington_Camp). The first Chieftains were
  [based there](https://www.wikiwand.com/en/articles/Shir_2) for training, and today's drivers train on
  [Challenger 2s](https://www.royalarmouredcorps.org.uk/blog/bovington/). The Royal Tank Corps had
  the [Vickers Medium](https://en.wikipedia.org/wiki/Vickers_Medium_Mark_II) from 1925 to 1938.
* **Fort Meade**, Maryland, home of the
  [Tank School](https://www.hmdb.org/m.asp?m=19703) until 1932 and of the
  [66th Infantry's light tanks](https://home.army.mil/meade/about/history). The post museum's
  [Mark VIII](https://en.wikipedia.org/wiki/Mark_VIII_tank) served with the 301st and then the 17th
  Tank Battalion.
* **Munster**, in Lower Saxony. The demonstration battalion there, Panzerlehrbataillon 93, was the
  [first with the Leopard 1](https://en.wikipedia.org/wiki/9th_Panzerlehr_Brigade_(Bundeswehr)), and
  [the first with the Leopard 2](https://www.joint-forces.com/features/30910-bundeswehr-leopard-2-mbt-at-40-part-1),
  from August 1980.
* **Puckapunyal**, Victoria, the Australian Army's School of Armour:
  [Centurions, then Leopards, then Abrams](https://en.wikipedia.org/wiki/Tanks_in_the_Australian_Army).
* **East Fuji**, Japan. The Fuji School's tank unit has had the
  [Types 61, 74, 90 and 10](https://trafficnews.jp/post/84897/2); in the late 1970s the
  [Type 61 was still its mainstay](https://trafficnews.jp/post/583190).
* **Fort Irwin**, California, the National Training Center, with the
  [M1 from June 1984](https://www.globalsecurity.org/military/agency/army/ntc.htm).

The ground is documented and the type is what the country's army then had as its main tank:

* **Fort Knox**, Kentucky, home of the [Armor School](https://www.army.mil/article/59527) from 1940
  until it moved to Fort Benning in 2010 and 2011, so no tank drives there at the Present.
  [Tanks drilled there](https://trumanlibrary.gov/photograph-records/63-1154-06) in February 1951;
  the photograph's record doesn't name them.
* **Kubinka**, near Moscow, the army's tank
  [proving ground since 1931](https://rg.ru/2016/07/09/bronetankovyj-poligon-v-kubinke-otmetil-85-letie.html).
  The [T-72 and the T-80](https://rg.ru/2021/06/03/v-brone-10-chasov-bez-otdyha-lish-odin-iz-epizodov-raboty-tankistov-ispytatelej.html)
  passed their trials with its institute. The T-54, T-62 and T-90 are inferred.
* Bovington's Centurion and Challenger 1.

Estimates: every circuit, how many tanks drive together, their speeds and their paints. The circuits
were traced by eye over today's tracks and cleared ground in Sentinel-2 pictures (Copernicus
Sentinel data 2020 to 2025). At Bovington, Puckapunyal and East Fuji they follow the tracks
themselves. The same circuit is driven at every stop. A type's sizes are the published ones; one
model stands for all its marks, so an Abrams is the same in 1991 and at the Present.
