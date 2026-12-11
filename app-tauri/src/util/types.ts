import { createSpinComponent } from "./spin";

/** Spin 配置：Arco Spin props + 挂载目标 */
export type SpinConfig = {
  size?: number;
  loading?: boolean;
  tip?: string;
  dot?: boolean;
  target?: HTMLElement | string;
};

/** @name 获取createSpinComponent函数的返回值类型 **/
export type SpinInstance = ReturnType<typeof createSpinComponent>;
