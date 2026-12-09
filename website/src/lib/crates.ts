export const CRATE_NAME = "rdevsweep";
export const CRATES_IO_URL = `https://crates.io/crates/${CRATE_NAME}`;
export const CRATES_API_URL = `https://crates.io/api/v1/crates/${CRATE_NAME}`;
export const CRATES_BADGE_URL = `https://img.shields.io/crates/v/${CRATE_NAME}.svg?label=crates.io`;
export const DOCS_RS_URL = `https://docs.rs/${CRATE_NAME}/latest/${CRATE_NAME}/`;

export type CrateInfo = {
  name: string;
  version: string;
  createdAt: string | null;
  downloads: number | null;
};

/**
 * Fetch the newest published version from crates.io.
 * Cached for 1 hour so deploys stay fresh without manual bumps.
 */
export async function getCrateInfo(): Promise<CrateInfo> {
  try {
    const res = await fetch(CRATES_API_URL, {
      next: { revalidate: 3600 },
      headers: {
        Accept: "application/json",
        "User-Agent":
          "devsweep-website (https://devsweep.arwindpianist.com; arwin@arwindpianist.com)",
      },
    });

    if (!res.ok) {
      throw new Error(`crates.io HTTP ${res.status}`);
    }

    const data = (await res.json()) as {
      crate?: {
        name?: string;
        max_version?: string;
        newest_version?: string;
        updated_at?: string;
        downloads?: number;
      };
    };

    const version =
      data.crate?.newest_version ?? data.crate?.max_version ?? null;
    if (!version) {
      throw new Error("crates.io response missing version");
    }

    return {
      name: data.crate?.name ?? CRATE_NAME,
      version,
      createdAt: data.crate?.updated_at ?? null,
      downloads: data.crate?.downloads ?? null,
    };
  } catch {
    return {
      name: CRATE_NAME,
      version: "latest",
      createdAt: null,
      downloads: null,
    };
  }
}
