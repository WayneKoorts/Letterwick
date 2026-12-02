export type Appointment = {
  id: number | null;
  source: number | null;
  title: string;
  day: string;
  start: number;
  finish: number;
  place: string;
};
export function shift(day: string, n: number) {
  const d = new Date(day + "T12:00:00Z");
  d.setUTCDate(d.getUTCDate() + n);
  return d.toISOString().slice(0, 10);
}
export function monday(day: string) {
  return shift(day, -((new Date(day + "T12:00:00Z").getUTCDay() + 6) % 7));
}
export function clock(n: number) {
  return (
    String(Math.floor(n / 60)).padStart(2, "0") +
    ":" +
    String(n % 60).padStart(2, "0")
  );
}
export function minutes(v: string) {
  const [h, m] = v.split(":").map(Number);
  return h * 60 + m;
}
export function lanes(items: Appointment[]) {
  const result: { event: Appointment; lane: number; count: number }[] = [];
  const sorted = items
    .filter((e) => e.start >= 0)
    .sort((a, b) => a.start - b.start || b.finish - a.finish);
  let group: typeof result = [],
    ends: number[] = [];
  function flush() {
    for (const item of group) {
      item.count = ends.length;
      result.push(item);
    }
    group = [];
    ends = [];
  }
  for (const event of sorted) {
    if (ends.every((end) => end <= event.start)) flush();
    let lane = ends.findIndex((end) => end <= event.start);
    if (lane < 0) lane = ends.length;
    ends[lane] = event.finish;
    group.push({ event, lane, count: 1 });
  }
  flush();
  return result;
}
