---
title: "Library Validation"
date: 2026-DEC-14
author: "Mark Shaffer"
description: "Represents the mocha / chai tests and grcov coverage reports validating the codemelted.js and codemelted.rs modules."
tags: [JavaScript, Rust, web, mocha, chai, grcov, test runner]
image: "https://codemelted.dev/assets/images/logo-codemelted-dev.png"
twitter_site: "@CodeMeltedDEV"
---

<cm-page-header title="Library Validation"></cm-page-header>

<center>
  <button style="cursor: pointer;" onclick="open_test('/codemelted_js/tests/browser-tester.html');">codemelted_js Browser Tester</button>
  &nbsp;
  <button style="cursor: pointer;" onclick="open_test('/codemelted_rs/coverage/src/index.html');">codemelted_rs Coverage Report</button>
  <br><br>
</center>

<div style="height: 0px; overflow: hidden; padding-bottom: 1024px; position: relative;">
  <iframe id="frm_test" allowfullscreen="" src="" style="border: 0; height: 100%; left: 0; position: absolute; top: 0; width: 100%;"></iframe>
</div>

<script>
  function open_test(url) {
    document.getElementById("frm_test").src = url;
  }
  open_test("/codemelted_js/tests/browser-tester.html");
</script>

<cm-page-footer></cm-page-footer>