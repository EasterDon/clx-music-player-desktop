import { defineComponent, createApp, h, CSSProperties } from "vue";
import type { SpinConfig, SpinInstance } from "./types";
import { Spin } from "@arco-design/web-vue";

/** @name 单例 **/
let singleInstance: SpinInstance | undefined = undefined;

/** @name 创建Spin组件 **/
export const createSpinComponent = (options: SpinConfig) => {
  const spinComponent = defineComponent({
    name: "Spin",
    setup() {
      const { target: _target, ...spinProps } = options;
      return () => h("div", null, h(Spin, { ...spinProps, loading: true }));
    },
  });
  const spinInstance = createApp(spinComponent);
  const vm = spinInstance.mount(document.createElement("div"));

  const close = () => {
    vm.$el?.parentNode?.removeChild(vm.$el);
    spinInstance.unmount();
    singleInstance = undefined;
  };

  return {
    close,
    get $el(): HTMLElement {
      return vm.$el;
    },
  };
};

/** 入口函数 **/
const spin = (options: SpinConfig = {}): SpinInstance => {
  if (singleInstance) return singleInstance;
  const resolved = resolveOptions(options);
  const instance = createSpinComponent({
    ...resolved,
  });
  addStyle(instance);
  (resolved.target! as HTMLElement).appendChild(instance.$el);
  singleInstance = instance;
  return instance;
};

/** 配置预处理，主要处理额外扩展的target属性，target不传，则默认使用body作为挂载节点 **/
const resolveOptions = (options: SpinConfig): SpinConfig => {
  let target: HTMLElement;
  const isString = (val: unknown): val is string => typeof val === "string";
  if (isString(options.target)) {
    target =
      document.querySelector<HTMLElement>(options.target) ?? document.body;
  } else {
    target = options.target || document.body;
  }
  return {
    ...options,
    target,
  };
};

/** 处理样式 **/
const addStyle = (instance: SpinInstance) => {
  const maskStyle: CSSProperties = {
    position: "fixed",
    zIndex: 2000,
    top: 0,
    right: 0,
    bottom: 0,
    left: 0,
    backgroundColor: "rgba(0, 0, 0, 0.3)",
    display: "flex",
    justifyContent: "center",
    alignItems: "center",
  };
  for (const [key, value] of Object.entries(maskStyle)) {
    instance.$el.style[key as unknown as number] = value;
  }
};

export { spin };
