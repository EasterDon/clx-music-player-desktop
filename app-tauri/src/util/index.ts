let delay_timer: ReturnType<typeof setTimeout> | null = null;
let delay_resolve: ((completed: boolean) => void) | null = null;

/** 取消进行中的 delay；若有等待中的 Promise，以 `false` resolve。 */
export const cancel_delay = () => {
  if (delay_timer !== null) {
    clearTimeout(delay_timer);
    delay_timer = null;
  }
  if (delay_resolve) {
    const resolve = delay_resolve;
    delay_resolve = null;
    resolve(false);
  }
};

/**
 * 可取消的延时。正常结束 resolve `true`；被 `cancel_delay` 打断 resolve `false`。
 * 同一时刻只保留一个 timer（演奏循环串行 await）。
 */
export const delay = (delay_time: number): Promise<boolean> => {
  cancel_delay();
  return new Promise((resolve) => {
    delay_resolve = resolve;
    delay_timer = setTimeout(() => {
      delay_timer = null;
      delay_resolve = null;
      resolve(true);
    }, delay_time);
  });
};
