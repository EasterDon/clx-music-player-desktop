type MusicListItem = {
  id: number;
  author: string;
  name: string;
  mp3_url: string;
  cover_url: string;
};

type MusicList = Array<MusicListItem>;

/** 与后端 GET /clx/music 分页 data 一致 */
type MusicListPage = {
  items: MusicListItem[];
  page: number;
  page_size: number;
  total: number;
};

type MusicListQuery = {
  page?: number;
  page_size?: number;
  q?: string;
};

type MusicChars = Array<string | number>;

type Lyrics = Array<{ time: number; content: string }>;

/** 与后端 /clx/app 返回的 data 字段一致 */
type App_Info = {
  id: number;
  announcement: string;
  app_version: string;
  app_download_link: string;
  app_version_description: string;
};

type Api_Envelope<T> = {
  data: T;
};

type Api_Error = {
  error: string;
};
