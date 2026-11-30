# Optimisation

On the Optimize page, the program searches the factor space for the settings that give the best compromise between all response goals, based on the models fitted on the Analysis page and the goals set on the Responses sheet. This page also covers environmental and noise factors, adjustment laws, and the Next run section of the Runs page.

Related pages:

- Goals, limits, weights and importances are entered on the Responses sheet: [setup-and-data.md](setup-and-data.md).
- Model terms, transformations and fit statistics: [models.md](models.md) and [analysis.md](analysis.md).
- Factor roles and design construction: [designs.md](designs.md).
- The JSON method names behind the page are listed in [../API.md](../API.md#optimisation).

## Requirements

- At least one response has a goal other than `None`.
- Each response with a goal has a fitted model. A response without a model is skipped and the Solutions section shows a note.
- Hold values lie inside the factor range. A value outside it is rejected with an error message.

The program predicts every response on the original scale. If a response model uses a transformation, the prediction is transformed back before the desirability is computed. With block factors, the prediction is the average over all block levels.

## Goals and desirability

Each response with a goal is converted to an individual desirability `d` between 0 (unacceptable) and 1 (fully acceptable). The overall desirability `D` combines them. The method is the one of Derringer and Suich.

### Goal settings

These columns are set on the Responses sheet. The Goals list at the top of the Optimize page shows them read-only, as `name: goal  [lower – upper]`, with `[lower → target – upper]` for goal Target. A limit that is empty on the Responses sheet shows as `…`. A response with goal `None` is listed in muted colour without limits.

| Option | Meaning | Default |
|---|---|---|
| Goal | `None`, `Maximize`, `Minimize`, `Target` or `In range`. | `None` |
| Lower | Lower limit of acceptable values. | Smallest observed value of the response |
| Target | Ideal value. Used by goal `Target` only. | Midpoint of Lower and Upper |
| Upper | Upper limit of acceptable values. | Largest observed value of the response |
| Weight | Shape exponent `w` of the desirability curve, 0.1 to 10. Below 1 the curve is lenient, above 1 it is strict. | 1 |
| Importance | Relative importance of the response in `D`, 1 to 5. | 3 |

Lower, Target and Upper must be in ascending order. Weight must be positive.

### Individual desirability

`y` is the predicted response. `L`, `T`, `U` are Lower, Target, Upper. `w` is Weight.

| Goal | Formula |
|---|---|
| `Maximize` | `d = 0` for `y <= L`; `d = ((y - L) / (U - L))^w` for `L < y < U`; `d = 1` for `y >= U` |
| `Minimize` | `d = 1` for `y <= L`; `d = ((U - y) / (U - L))^w` for `L < y < U`; `d = 0` for `y >= U` |
| `Target` | `d = 0` for `y < L` or `y > U`; `d = ((y - L) / (T - L))^w` for `L <= y <= T`; `d = ((U - y) / (U - T))^w` for `T < y <= U`; `d = 1` at `y = T` |
| `In range` | `d = 1` for `L <= y <= U`; `d = 0` outside |
| `None` | The response does not enter `D`. Its prediction is still shown in the result table. |

The weight bends the curve between the limits:

- `w = 1`: `d` rises linearly.
- `w > 1`: `d` stays low until `y` is close to the goal. A response must be near its target to score well.
- `w < 1`: `d` rises quickly. A response far from the goal still scores acceptably.

Example, goal `Minimize`, `L = 50`, `U = 250`, `y = 150`:

```
w = 1:   d = (250 - 150) / 200        = 0.50
w = 2:   d = 0.50^2                   = 0.25
w = 0.5: d = 0.50^0.5                 = 0.71
```

Limits that are too narrow make `d` zero for most of the factor space. Limits left at the observed range make the best observed value the only point with `d = 1` for goals `Maximize` and `Minimize`. Set Lower and Upper to the values that are acceptable in practice.

### Overall desirability

`D` is the weighted geometric mean of the individual desirabilities, taken over the responses with a goal:

```
D = d1^(I1/S) * d2^(I2/S) * ... * dk^(Ik/S),   S = I1 + I2 + ... + Ik
```

`Ii` is the Importance of response `i`. The exponents add up to 1, so `D` lies between 0 and 1.

- `D = 0` as soon as one response has `d = 0`. A single unacceptable response makes the whole setting unacceptable.
- A response with higher Importance has a larger exponent, so its `d` has more influence on `D`.
- `D = 1` only if every response is fully acceptable.

Worked example (project `field-heat-pump-sequential-data.sdoe`). Electricity: `Minimize`, `L = 50`, `U = 250`, Importance 3. Discomfort: `Minimize`, `L = 0`, `U = 6`, Importance 4. At the point with Electricity 242.4 and Discomfort 3.0697:

```
d(Electricity) = (250 - 242.4) / 200  = 0.0380
d(Discomfort)  = (6 - 3.0697) / 6     = 0.4884
D = 0.0380^(3/7) * 0.4884^(4/7)       = 0.1635
```

The program reports `D = 0.1634` for this point. The small difference comes from the rounding of the two values shown.

## The Optimize page

The page is one form with a settings panel on the left and the results on the right. On a narrow screen the results are below the settings. All controls are plain form fields and buttons. A button sends the whole page to the server, which stores the settings, runs the calculation of the button and shows the page again.

### Settings panel

| Control | Meaning |
|---|---|
| Goals | Read-only list of the goals and limits of every response. Goals set to `None` are in muted colour. |
| Environment and noise | One entry per environmental and noise factor, in the colour of its role: the factor name, a mode list (Fixed or Random), a Value field and, for numeric factors, Mean and SD fields. A categorical factor has a list of its levels instead of the Value field and has no Mean and SD. Value is used by mode Fixed, Mean and SD by mode Random. See [Environmental and noise factors](#environmental-and-noise-factors). |
| Hold factors | One entry per controlled factor: a check box with the factor name and a field for the value (a list of levels for a categorical factor). When the box is checked, the factor is held at the value in its field and is not searched. When it is not checked, the factor is free within its range and the field is ignored. |
| Optimize | Runs the search and shows the solutions. |
| Solutions | Number of solutions to list. Default 8, from 1 to 100. |
| Adjustment law | A list of the numeric environmental factors and the Compute button. See [Adjustment law](#adjustment-law). Shown only when the project has a numeric factor with the role Environmental. |

Hold factors:

- A numeric factor takes a value inside its range. A categorical factor takes one of its levels. An empty field of a checked categorical factor takes its first level.
- Mixture components can be held. The held components reduce the sum that the free components must reach. The program reports an error if the held components leave no valid blend within the component bounds.
- The settings of the panel are stored in the project every time a button of the Optimize page sends the form: Optimize, Update, Profile, Add as confirmation run, Compute, Apply, the Enter key, and a click on another tab. Each change of a setting is one undo step. The Undo, Redo, New, Open and Open example buttons do not store the settings first.
- When a setting is rejected (for example a hold value outside the range), the message is shown at the top of the page and the settings are not stored.

### Computation per request

The server keeps no results. Each time the page is shown after the Optimize button has been used in the current project, the server computes the solutions again from the stored settings and the current models, together with the profile below them. The same holds for the adjustment law once Compute has been used. Every button of the page therefore repeats these calculations, and each can take several seconds for large problems. A calculation that exceeds the time limit of the server (300 seconds by default, see [Web version](web.md#command-line)) ends with an error page. The Back button of the browser returns to the previous page with its project. The search uses a fixed random seed, so the repeated calculations give the same solutions. The page forgets the solutions, the profile and the law when New, Open or Open example loads a different project.

### Search

Pressing Optimize runs the following search (the same search runs again each time the page is shown, as described above):

1. The program builds the list of free decision factors: controlled factors that are not held. A controlled factor that is in no model of a response with a goal (nor the parent of a conditional factor in such a model) has no effect on the desirability; it is held at its centre, and a note above the table names it.
2. Categorical factors are enumerated over their levels. Discrete factors are also enumerated when the number of level combinations is at most 48. With more combinations, 48 random combinations of categorical levels are used and discrete factors are searched as continuous factors and rounded to the nearest level afterwards.
3. For each combination, 30 random starting points are scored. The four best starts are refined with a Nelder-Mead simplex search. A warm start from a previous solution is used by the adjustment law.
4. The levels of discrete and categorical factors are then adjusted one factor at a time, and the continuous factors are searched again with the levels held. This repeats up to three times while the score improves.
5. The results are sorted by `D`. Settings closer than 0.04 coded units on every numeric factor, with identical levels, count as the same solution. Only the best of such a group is kept.

The search uses a fixed random seed. The same project and settings give the same result. The result is a local search from many starts and does not prove that no better setting exists.

The Solutions field sets the number of solutions that the list shows (8 by default, at most 100). The list can be shorter, because duplicates are removed.

### Solutions

The Solutions section appears below the settings after Optimize has been pressed.

| Column | Meaning |
|---|---|
| `#` | Rank by `D`. Row 1 is highlighted. |
| Desirability | Overall desirability `D` of the setting. |
| One column per free decision factor | Setting in original units. A factor that a condition makes inactive shows `—`. |
| One column per modelled response | Predicted value. In robust mode, the mean over the scenarios. |
| `<response> SD` | Robust mode only. Standard deviation of the prediction over the scenarios. |

Notes above the table:

- `Robust optimisation: desirability averaged over N combinations ...`: at least one environmental or noise factor is set to Random. The line `Desirability averaged over the random factors.` follows the notes in this case.
- `No setting satisfies all goals; the table lists the closest settings. Widen the limits on the Responses page.`: the best `D` is 0. The search then ranks settings by closeness to the goals, so the list is still ordered.
- `<response> has no fitted model`: the response is left out.

Below the table, one button per solution, **Profile 1**, **Profile 2** and so on, loads that solution into the profiler. After Optimize, the profiler shows solution 1.

Example, project `field-heat-pump-sequential-data.sdoe`, environmental factors Fixed at their defaults (Outdoor temperature 1, Solar irradiation 1.85):

```
#  Desirability  Supply temperature  Fan speed  Preheat start  Electricity  Discomfort
1  0.7514        43.207              59.739     1.5295         147.34       0
```

Electricity gives `d = (250 - 147.34) / 200 = 0.5133`. Discomfort is 0, so `d = 1`. (Predictions within 10⁻⁹ of 0, relative to the largest observed value of the response, are shown as 0: an optimum on the limit of a goal can end a tiny distance from it.) Then `D = 0.5133^(3/7) * 1^(4/7) = 0.7514`.

## Desirability profiler

Below the solution table the Profile section shows a row of fields with the setting of every controlled factor and every environmental and noise factor, the desirability, the predicted responses, and a grid of small plots for that setting.

- One column per free decision factor. One row per response with a goal or a model, plus a last row, Desirability.
- Each plot shows the predicted response (or `D`) while one factor varies over its range. All other factors stay at the selected solution.
- The dashed vertical line marks the current setting of the factor.
- Categorical factors show one point per level. Discrete factors show points at their levels. Mixture components vary over their feasible range, and the other free components rescale in proportion so that the blend keeps its total.
- The bold line above the plots, Desirability, gives `D` at the current setting, with four decimals. The predicted value of each response with a goal follows it, as `name value`.
- The plots are fixed pictures. They do not react to the pointer.

Enter a value in a factor field and press **Update** to move that factor. All plots and `D` update. For a categorical factor the field is a list of levels. The modified setting replaces the loaded solution until the next Optimize or Profile button. Editing the fields of the profile does not change the stored settings of the panel. Use this to test how much `D` falls when a factor is moved away from the optimum, for example to a rounder value.

The plots show the response curves that the optimum depends on. A flat curve means the factor has little effect on that response near the solution. A curve of `D` with a sharp peak means that the solution is sensitive to the factor.

## Confirmation runs

The button **Add as confirmation run** is on the line with the desirability, above the plots. It adds one planned run to the Runs sheet:

- The point type is `confirmation`.
- The factor values are those in the fields of the Profile section, including any change made there.
- Environmental and noise factors take the value in their field of the Profile section. After Optimize this is the value of the Value field of the settings panel, whatever the mode of the factor.
- The run has status `planned` and no response values.

The page shows the message `Added a planned run on the Runs page.` and stays on the Optimize page.

To compare a confirmation run with the prediction:

1. Perform the run and enter the measured responses on the Runs page.
2. Compare them with the predicted values in the Solutions table (the response columns of the same row).
3. A measured value outside the prediction interval of the model indicates that the model is inadequate at that point. Prediction intervals are shown for a setting by the Next run page (see below) and by the prediction tools in [analysis.md](analysis.md).

The Optimize page itself does not compute the interval and does not mark the difference.

## Environmental and noise factors

Factors with the role Environmental or Noise are not set by the experimenter during use. The Environment and noise section lists them with their role colour. Each has a mode list with the entries Fixed and Random.

| Factor role | Meaning | Default mode |
|---|---|---|
| Environmental | A condition that varies and can be measured when the process runs (outdoor temperature, load, batch of material). The controlled factors can be adjusted to it. | Fixed |
| Noise | A condition that varies and is not adjusted to. | Random |

### Fixed

The factor is held at one value for the search. The Value field shows the current value (a list of levels for a categorical factor). The default is the centre of the factor range. Use Fixed to optimise for today's conditions.

Example, same project, cold and dull day (Outdoor temperature -5, Solar irradiation 0.5):

```
#  Desirability  Supply temperature  Fan speed  Preheat start  Electricity  Discomfort
1  0.1634        49.668              48.123     1.7651         242.4        3.0697
```

The controlled factors reach only `D = 0.1634` in this condition, against 0.7514 in the default condition.

### Random

The optimisation averages over a distribution of the factor and is robust to its variation.

| Field | Meaning | Default |
|---|---|---|
| Mean | Mean of the distribution (numeric factors). | Mean of the observed values in the runs |
| SD | Standard deviation of the distribution (numeric factors). | Standard deviation of the observed values in the runs |

If no values are observed, the mean is the centre of the factor range and the SD is a quarter of its range.

How the distribution is represented:

- A numeric factor is represented by three values with weights 1/6, 2/3, 1/6: `mean - sqrt(3)*SD`, `mean`, `mean + sqrt(3)*SD`. These match the mean and the SD of the distribution.
- A categorical factor is represented by all its levels, each with equal weight.
- Each combination of values of the random factors is a scenario. With 243 combinations or fewer, all combinations are used. With more, the program uses 200 random scenarios drawn with a fixed seed.

For each scenario the program computes the predicted responses and the overall desirability `D`. The result for a setting is the weighted mean of `D` over the scenarios. The program maximises this mean.

In the table, the predicted response is the mean over the scenarios, and `<response> SD` is the standard deviation over the scenarios. The SD column measures how much the response varies with the random factors at that setting. A solution with a low SD is robust.

The mean of `D` is not the same as `D` of the mean responses. A setting with a large spread has some scenarios with `D = 0`, which lowers the mean.

Example, Outdoor temperature Random with Mean 0 and SD 4, Solar irradiation Fixed at 1:

```
Robust optimisation: desirability averaged over 3 combinations of the random environmental and noise factors.
#  Desirability  Supply temperature  Fan speed  Preheat start  Electricity  Electricity SD  Discomfort  Discomfort SD
1  0.5893        47.032              53.421     1.5359         175.69       41.8            0           3.624
```

### Noise factors and robust design

Noise factors are random by default, so the search is robust to them without further setting. The program does not minimise the variance as a separate goal. It treats the variation indirectly: at a setting where a change of a noise factor moves a response out of its limits, some scenarios have a low `d`, and the mean `D` falls. Settings that make the response insensitive to the noise factor therefore score higher. This is effective only if the model contains interaction terms between the noise factor and the controlled factors. Without such terms the response varies with the noise factor in the same way at every setting. The SD column then differs little between solutions. For model terms see [models.md](models.md). For designs that include noise factors see [designs.md](designs.md).

A noise factor can be changed to Fixed to optimise for one noise condition.

## Adjustment law

An adjustment law gives the best setting of each controlled factor as a formula of one environmental factor. It replaces repeated optimisation runs when the condition changes during operation.

Select a factor in the list under Adjustment law and press **Compute**. The list contains the numeric factors with the role Environmental. Noise factors and categorical factors are not listed. The program stores the current settings of the panel and then:

1. Takes 13 equally spaced values of the selected factor from the lower to the upper end of its range.
2. At each value, optimises with that factor Fixed. Other environmental and noise factors keep their settings in the panel, and held factors stay held. Each search starts from the previous solution.
3. For each numeric controlled factor that is not held, fits a polynomial in the environmental factor to the 13 best settings by least squares. The polynomial has degree 2 (constant, linear and squared terms). Terms that change the setting by less than a millionth of its variation over the range are dropped.

The results appear in an Adjustment law section below the profile when the computation finishes, and stay below the results until a different project is loaded. The section is computed again each time the page is shown, for the factor selected in the list:

| Part | Meaning |
|---|---|
| Formulas | One line per numeric controlled factor that is not held, in the form `Setting = a + b*Env + c*Env^2    (R² = value)`. Spaces and hyphens in names become underscores. |
| Plots | One plot per formula. The points are the best settings (`Optimum`). The dashed line is the fitted law (`Fitted law`). |
| Table | The 13 values of the environmental factor, the desirability reached, and the best setting of each free controlled factor. Categorical factors appear in the table only. |

A factor whose best setting does not change over the range is shown as `Setting = value    (independent of Env)`.

How to read a law:

- To use it, insert the measured value of the environmental factor in the formula and set the controlled factor to the result.
- `R²` is the share of the variation of the best settings that the formula explains. A value near 1 means the formula follows the table closely.
- The desirability column shows how well any setting can do at each condition. If it falls at one end of the range, no adjustment compensates for that condition.
- A law is valid only inside the range of the environmental factor.

Example, project `field-datacentre-cooling-log-data.sdoe`, adjustment on Outdoor wet-bulb (IT load Fixed at its default of 725):

```
Chilled_water_setpoint = 9.64053 + 0.947819*Outdoor_wet_bulb - 0.033403*Outdoor_wet_bulb^2    (R² = 0.7361)
CRAH_fan_speed = 64.8285 + 5.67024*Outdoor_wet_bulb - 0.198093*Outdoor_wet_bulb^2    (R² = 0.7287)

Outdoor wet-bulb  Desirability  Chilled-water setpoint  CRAH fan speed
0                 1.0000        7.6485                  57.986
1.8333            1.0000        10.549                  62.85
3.6667            0.9735        15.426                  100
11                0.8180        15.426                  100
22                0.7423        15.426                  100
```

Both laws have a low R². From a wet-bulb temperature of about 3.7 on, the best setting stays at the same point (setpoint 15.426, fan speed 100, the upper limit of the fan speed), and a polynomial cannot follow a setting that rises and then stays level. The table is the better guide.

The best setting can also move along the edge of the range or jump between regions when the model has more than one good optimum. Example, same project, adjustment on IT load (Outdoor wet-bulb Fixed at its default of 11):

```
Chilled_water_setpoint = 20.4497 - 0.0127901*IT_load + 8.81386e-6*IT_load^2    (R² = 0.2965)
CRAH_fan_speed = -878.226 + 2.68966*IT_load - 0.00185328*IT_load^2    (R² = 0.9100)

IT load  Desirability  Chilled-water setpoint  CRAH fan speed
550      0.8818        16                      50
666.67   0.8238        16                      94.227
725      0.8180        15.426                  100
841.67   0.9361        16                      65.353
900      0.9789        16                      50
```

The setpoint is at the upper limit of 16 for most loads and falls to about 15.4 only around 725 kW, so its law has an R² of 0.30. The fan law follows the table (R² = 0.91). Check the table and the plot before relying on a law with a low R².

## Next run

The Next run section is at the bottom of the Runs page, below the Runs sheet, Paste and Import data. It is closed at first: its title, Next run, opens it. It suggests the settings of one more run for today's environmental conditions. The suggestion can be added to the Runs sheet.

| Control | Meaning | Default |
|---|---|---|
| Environmental factor fields | Today's value of each environmental factor, with units (a list of levels for a factor with levels). Absent when the project has no environmental factor. | Centre of the factor range. The values stay while the Runs page is shown and return to the centre when another tab has been shown. |
| Most informative | Suggests the settings that improve the model most. | Selected |
| Formula | A model formula for Most informative, in the formula language of [models.md](models.md). Shown only while Most informative is the mode of the last request. Empty: the model of the first response. | Empty |
| Best predicted | Suggests the settings with the best predicted outcome. | |
| Suggest | Computes the suggestion for the entered conditions. | |
| Add as planned run | Appends the suggestion to the Runs sheet and shows the message `Added a planned run.` Shown after a suggestion exists. | |

The table has the columns Factor and Value and lists every factor with its suggested value. Environmental factors are shown in muted colour, since they are the conditions that were entered. Factors made inactive by a condition show `—`. Below the table, the program lists the predicted value of every response with a 95% prediction interval. The suggestion is shown only on the page that Suggest produced: any other button clears it, so Add as planned run is used right after Suggest. An error, for example that no model is fitted or that no response has a goal for Best predicted, is shown as a message at the top of the page.

### Most informative

The program selects the settings of the designed factors at which a new run would add the most information about the model. The criterion is the prediction variance at the candidate point `x`:

```
v(x) = x' (X'X + 0.001 I)^-1 x
```

`X` is the model matrix of all runs that are not excluded. `x` is the model row of the candidate. The small term `0.001 I` keeps the matrix invertible when there are few runs. The program picks the point with the largest `v(x)`. At that point the current runs give the least information about the response. The program searches 40 random starting points, with coordinate exchange over a grid of factor levels. The environmental factors are held at the entered values.

The model is the model of the first response in the project.

Prediction variance is also a design quality measure: see [designs.md](designs.md). The suggestion usually lies at an edge or corner of the factor region, away from the existing runs.

Example, heat pump project, Outdoor temperature -5, Solar irradiation 0.5:

```
A: Supply temperature   30
B: Fan speed            58
C: Preheat start        0.5
D: Outdoor temperature  -5
E: Solar irradiation    0.5
Electricity: 169.17 (95% PI 156.3 to 183.1)
Discomfort: 32.628 (95% PI 25.67 to 39.59)
```

The suggestion lies at the edge of the region (Supply temperature 30 and Preheat start 0.5, the lowest values). The predictions show that the run is for information, not for a good outcome.

### Best predicted

The program runs the desirability search for the entered conditions: every environmental factor is Fixed at the entered value, and the best solution is used. Hold factors, noise factor settings and the goals are those of the Optimize page. Goals must exist, as for Optimize.

Example, same conditions, with Fan speed held at 70 on the Optimize page:

```
A: Supply temperature   47.222
B: Fan speed            70
C: Preheat start        1.7529
D: Outdoor temperature  -5
E: Solar irradiation    0.5
Electricity: 245.8 (95% PI 228.9 to 264)
Discomfort: 4.3091 (95% PI -2.893 to 11.51)
```

The prediction interval is the interval for one new observation: it covers the model uncertainty at the point plus the residual variation of a single run. It is wider than the confidence interval of the mean. A negative lower limit for a quantity that cannot be negative shows that the model is not precise at that point.

### Added runs

Add as planned run computes the suggestion again for the entered values and appends it as a run with status `planned`. The point type is `sequential` for Most informative and `best` for Best predicted. After the run is done, enter the responses on the Runs page. Repeat Suggest with the next set of conditions for sequential experimentation.

## Settings that persist

The settings of the Optimize page (mode, value, mean and SD of environmental and noise factors, and held values) are saved in the project file. They are stored each time a button of the Optimize page sends the form (see [Hold factors](#settings-panel)), so Save downloads them. They apply to Optimize, the profiler, the adjustment law and Best predicted. Deleting a factor removes its settings. The page forgets the result list, the profile and the law when New, Open or Open example loads another project.
