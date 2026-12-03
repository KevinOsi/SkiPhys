# Body model

## Segment parameters: de Leva (1996)

**Source:** P. de Leva, "Adjustments to Zatsiorsky-Seluyanov's segment inertia parameters", *J. Biomech.* 29(9):1223–1230, 1996.

The values come from the BMC biomechanics notebooks (M. Duarte, `demotu/BMC`, files `data/BSPmale_ZdeLeva.txt` and `data/BSPfemale_ZdeLeva.txt`, CC-BY-4.0), which reproduce de Leva's table. The original paper's PDF could not be downloaded to cross-check, so one spot-check against the paper is still to do.

**Columns:**
- **Mass:** fraction of body mass.
- **CoM:** centre of mass, as a fraction of segment length from the first endpoint.
- **Rg:** radius of gyration (sagittal, transverse, longitudinal), as a fraction of segment length.

### Male

| Segment | Endpoints | Mass | CoM | Rg sag | Rg trans | Rg long |
|---|---|---|---|---|---|---|
| Head | vertex – mid-gonion | 0.0694 | 0.5976 | 0.362 | 0.376 | 0.312 |
| Trunk | suprasternale – mid-hip | 0.4346 | 0.4486 | 0.372 | 0.347 | 0.191 |
| Upper trunk | suprasternale – xiphion | 0.1596 | 0.2999 | 0.716 | 0.454 | 0.659 |
| Middle trunk | xiphion – navel | 0.1633 | 0.4502 | 0.482 | 0.383 | 0.468 |
| Lower trunk | navel – mid-hip | 0.1117 | 0.6115 | 0.615 | 0.551 | 0.587 |
| Upper arm | shoulder – elbow joint centres | 0.0271 | 0.5772 | 0.285 | 0.269 | 0.158 |
| Forearm | elbow – wrist joint centres | 0.0162 | 0.4574 | 0.276 | 0.265 | 0.121 |
| Hand | wrist – 3rd knuckle | 0.0061 | 0.7900 | 0.628 | 0.513 | 0.401 |
| Thigh | hip – knee joint centres | 0.1416 | 0.4095 | 0.329 | 0.329 | 0.149 |
| Shank | knee – ankle joint centres | 0.0433 | 0.4395 | 0.251 | 0.246 | 0.102 |
| Foot | heel – toe tip | 0.0137 | 0.4415 | 0.257 | 0.245 | 0.124 |

### Female

| Segment | Mass | CoM | Rg sag | Rg trans | Rg long |
|---|---|---|---|---|---|
| Head | 0.0668 | 0.5894 | 0.330 | 0.359 | 0.318 |
| Trunk | 0.4257 | 0.4151 | 0.357 | 0.339 | 0.171 |
| Upper trunk | 0.1545 | 0.2077 | 0.746 | 0.502 | 0.718 |
| Middle trunk | 0.1465 | 0.4512 | 0.433 | 0.354 | 0.415 |
| Lower trunk | 0.1247 | 0.4920 | 0.433 | 0.402 | 0.444 |
| Upper arm | 0.0255 | 0.5754 | 0.278 | 0.260 | 0.148 |
| Forearm | 0.0138 | 0.4559 | 0.261 | 0.257 | 0.094 |
| Hand | 0.0056 | 0.7474 | 0.531 | 0.454 | 0.335 |
| Thigh | 0.1478 | 0.3612 | 0.369 | 0.364 | 0.162 |
| Shank | 0.0481 | 0.4352 | 0.267 | 0.263 | 0.092 |
| Foot | 0.0129 | 0.4014 | 0.299 | 0.279 | 0.139 |

The endpoints are the same as for the male table.

## Still needed
- **Segment lengths as a fraction of height:** de Leva gives reference lengths, but they aren't in the files read. Find a citable source before building the mannequin.
- **Boot and ski mass:** ski boots weigh about 1.5–2 kg each and skis with bindings about 3–4 kg per ski (rough, to be sourced). These affect the centre of mass and leg inertia.
- **Caveat:** de Leva's values were derived from normal-weight young adults. Later work shows larger errors for other populations. Good enough for visualisation.
