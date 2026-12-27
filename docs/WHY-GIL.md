# Why GIL?

[한국어](WHY-GIL.ko.md) · [Back to GIL](../README.md)

GIL started with a promise I made to a friend.

I studied physics and now work in AI. A friend of mine studies materials in the liquid crystal phase. They run experiments and work out the mathematics to explain what they observe. Between the two, there’s little time to spare.

I was convinced AI could help with the research. Yet my friend mostly used it as a chatbot. When I asked why, they told me they knew they could get more out of it. They just hadn't seen enough value yet to take time away from research to learn how.

That got me thinking. Why should a physicist have to learn how to work with an agent?

I promised my friend I'd find a way for AI to work alongside them as a fellow scientist, without asking them to study AI first.

I started out wondering how AI could become a scientist. Over time, the question got more specific. How could an agent keep a record of its reasoning, test an idea and draw a better conclusion from a failed experiment?

## Strawberries and thermometers

After I made that promise, I joined a team in an agricultural competition. I was responsible for data analysis and AI. The challenge was to grow hydroponic strawberries in a box equipped with sensors and remotely controlled devices. We wanted to maximize both the yield we could ship and the quality of the fruit.

For the qualifying round, we got a short stretch of sensor readings from a real farm. The organizers had the rest. Our job was to predict what the sensors would read next.

> When the air temperature inside the box changes, how long does it take for the growing medium around the strawberry roots to respond?

We had very little time to estimate missing values, filter outliers and cross-check the readings against weather data. As the AI and I tried different approaches, earlier findings would slip out of context. Sometimes we'd get so absorbed in an experiment that we'd lose sight of what we were trying to predict.

After a long conversation, I'd often find myself asking the same question.

**So what did we find out?**

Sometimes the AI would say we'd gone as far as we could and suggest asking the organizers. But estimating the values they knew was the whole point of the competition. I wanted a collaborator who could help me figure out what we could still test with the data we had.

Our team placed fourth on the data analysis portion of the qualifying round. What stuck with me was how well the AI and I scored on one prediction that very few other teams had figured out. GIL didn't exist yet. I was prompting the AI through each step by hand, asking it to formulate a hypothesis, run an experiment and write down the results.

## A folder for every experiment

I started with folders named Experiment 1, Experiment 2, Experiment 3. I kept having to recreate the same files in each one. So I switched to Git. Form a hypothesis, commit. Run the experiment, commit. Draw a conclusion, commit.

A small correction to a document or a dataset rarely coincided with the end of a meaningful step in the experiment. I kept having to decide what to stage and when to branch.

The bigger problem surfaced when I picked up an experiment in a fresh session. Even with the plan, the code and the results on disk, the agent would make the same mistakes again. It was hard to reconstruct what we'd noticed along the way or why we'd abandoned a promising approach.

**I wanted to roll back the code that failed. I wanted to keep the reason we rolled it back.**

## Two things in one version

I kept thinking about Git's `revert`. Undoing a change adds a new commit to the history. Could the things we learned accumulate in much the same way?

I started calling the files we worked on the **World** and what we learned through our experiments the **Self**. I wanted each version to hold both. I pictured each version as a dot. Connect the dots and you'd have a graph showing how the agent arrived at its current judgment. I gradually put this approach to work in my day job, where it grew into GIL.

In GIL, **Revisit** restores files to an earlier state. The failed attempt and the evidence recorded at the time stay on the graph. An agent in a new session can read that record to decide what to try next. It's like resetting the apparatus and turning to the next page in the same lab notebook.

## A promise I'm still working on

At the time, my friend hadn't tried GIL. They worked exclusively on Windows, and I was still preparing the Windows release.

GIL is now available for Windows 11 x64 in the [Microsoft Store](https://apps.microsoft.com/detail/9PFWKW0PPZ68).

I'd like to learn from your experience. If you have a problem you want to solve, even if you're unsure where to start, describe it in your own words. If an approach fails, try picking up the work the next day in a fresh session.

**Did you have to explain all over again why you gave up on yesterday's approach?**

I'd love to hear what GIL carried forward and what it missed, especially if keeping records got in your way. Share only what you're comfortable making public in [GitHub Discussions](https://github.com/hyun06000/gil/discussions). You can leave out your research data and chat logs.

[Try the session switch in a browser replay](https://hyun06000.github.io/gil/) · [Use GIL on your own project](../INSTALL.md)
