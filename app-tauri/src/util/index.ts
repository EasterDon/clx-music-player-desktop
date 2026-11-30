export const delay = async (delay_time: number): Promise<boolean> => {
  return new Promise((resolve) => {
    setTimeout(() => resolve(true), delay_time);
  });
};
