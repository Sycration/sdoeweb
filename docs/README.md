# sdoe user documentation

These pages describe the features of the sdoe application: every option, what
each statistical quantity means, and worked examples. For building the program
see the README of the source tree; for the engine's JSON interface see
the [engine API](api).

The **Help** link of the toolbar opens these pages in a new browser tab, so that
the project in the application tab stays. The sidebar of the help pages lists the
pages and has a search field. The search finds the sections that contain every
word of the query; words match at the start of a word, regardless of case. The
results are a list of links to the sections, with a short excerpt. Use the Back
and Forward buttons of the browser to move between pages. The pages of the web
version are also at `/help/<page>`, for example `/help/analysis`.

| Page | Contents |
|---|---|
| [Setup and data](setup-and-data.md) | Projects, factors and their roles, conditional factors, responses, data entry, import and export, reports, R scripts |
| [Designs](designs.md) | Every design type and its options, design evaluation, choosing a design |
| [Models](models.md) | Formula language, coding, transforms, model selection, equations |
| [Analysis](analysis.md) | ANOVA, fit statistics, coefficients, diagnostics, screening, canonical analysis, plots, signal-to-noise |
| [Optimisation](optimisation.md) | Desirability, environmental and robust optimisation, adjustment law, next run, confirmation runs |
| [Web version](web.md) | How the web version works: stateless design, toolbar, editing, downloads, addresses, limits, command line options, running behind a proxy |
| [Engine API](api) | The JSON interface of the sdoe-core engine (a copy of the engine's API description; the web pages call it) |

## Workflow

A typical study passes through the pages of the application in order:

1. **Setup**: define the factors and responses.
2. **Design**: generate the runs.
3. **Runs**: carry out the experiment and enter the measured responses.
4. **Analysis**: fit and refine a model for each response.
5. **Optimize**: find the factor settings that best meet the goals for all
   responses, then confirm them with new runs.

Data from earlier experiments or from production records can enter at step 3
through CSV import, without a generated design.
