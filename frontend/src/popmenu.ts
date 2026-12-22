const MENU_SHARE = 0.75;
const MENU_PAD = 4;

const menuCap = (top: number): number => Math.max(0, Math.min(Math.floor(window.innerHeight * MENU_SHARE), Math.floor(window.innerHeight - top - MENU_PAD)));

const listOf = (pop: HTMLElement): HTMLElement | null => pop.querySelector<HTMLElement>(":scope > .ext-pop-list");

function showMore(pop: HTMLElement, list: HTMLElement, instant = false): void {
  const more = !pop.hidden && list.scrollHeight - list.clientHeight - list.scrollTop > 1;
  if (instant) pop.classList.add("no-fade");
  pop.classList.toggle("has-more", more);
  if (instant) {
    void getComputedStyle(pop.lastElementChild ?? pop).opacity;
    pop.classList.remove("no-fade");
  }
}

function fit(pop: HTMLElement): void {
  pop.style.translate = "";
  const box = pop.getBoundingClientRect();
  const over = box.right - (window.innerWidth - MENU_PAD);
  if (over > 0) pop.style.translate = `${-Math.ceil(Math.min(over, Math.max(0, box.left - MENU_PAD)))}px 0`;
  pop.style.maxHeight = `${menuCap(Math.max(MENU_PAD, pop.getBoundingClientRect().top))}px`;
}

export function openPop(pop: HTMLElement): void {
  const list = listOf(pop);
  pop.style.visibility = "hidden";
  pop.hidden = false;
  fit(pop);
  if (list) {
    list.scrollTop = 0;
    showMore(pop, list, true);
  }
  pop.style.visibility = "";
}

export function syncPop(pop: HTMLElement): void {
  const list = listOf(pop);
  if (list) showMore(pop, list);
}

export function watchPop(pop: HTMLElement): void {
  const list = listOf(pop);
  if (!list) return;
  list.addEventListener("scroll", () => showMore(pop, list), { passive: true });
  window.addEventListener("resize", () => {
    if (pop.hidden) return;
    fit(pop);
    showMore(pop, list);
  });
}
