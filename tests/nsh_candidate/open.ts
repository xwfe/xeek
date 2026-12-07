import { open } from "nsh/test";

type OpenOptions = Parameters<typeof open>[1];
type App = Awaited<ReturnType<typeof open>>;

export function unsupported(error: unknown) {
  return (error as { code?: string }).code === "ERR_NSH_TEST_UNSUPPORTED";
}

export function noteSkip(reason: string) {
  console.log(`NSH_SKIP ${reason}`);
}

export function noteFallback(reason: string) {
  console.log(`NSH_FALLBACK ${reason}`);
}

function keys(options: OpenOptions) {
  return Object.keys(options).sort().join(",");
}

// 设备目标不接受视口/平台选项，退回设备全屏并留计数标记。
export async function openApp(path: string, options?: OpenOptions): Promise<App> {
  if (!options) return open(path);
  try {
    return await open(path, options);
  } catch (error) {
    if (!unsupported(error)) throw error;
    noteFallback(`openApp ${path} keys=${keys(options)}`);
    return open(path);
  }
}

// 只在目标能接受指定视口/平台时运行；否则跳过该用例并留计数标记。
export async function openSized(path: string, options: OpenOptions): Promise<App | null> {
  try {
    return await open(path, options);
  } catch (error) {
    if (unsupported(error)) {
      noteSkip(`openSized ${path} keys=${keys(options)}`);
      return null;
    }
    throw error;
  }
}
