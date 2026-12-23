const home = document.getElementById("home");
const feed = home.querySelector("section");
let pageScroll = 0;
let feedScroll = 0;

function show() {
  const target = document.getElementById(decodeURIComponent(location.hash.slice(1)));
  const reading = target !== null && target.matches(".note");

  // a hidden element forgets its scroll position
  if (reading && !home.hidden) {
    pageScroll = scrollY;
    feedScroll = feed.scrollTop;
  }

  const returning = !reading && home.hidden;
  home.hidden = reading;
  document.body.classList.toggle("reading", reading);
  for (const note of document.querySelectorAll(".note")) {
    note.hidden = note !== target;
  }

  if (reading) {
    scrollTo(0, 0);
  } else if (returning) {
    scrollTo(0, pageScroll);
    feed.scrollTop = feedScroll;
    if (target) target.scrollIntoView();
  }
}

addEventListener("hashchange", show);
show();
