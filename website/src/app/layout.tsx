import type { Metadata, Viewport } from "next";
import { JetBrains_Mono, Space_Grotesk } from "next/font/google";
import "./globals.css";

const display = Space_Grotesk({
  variable: "--font-display",
  subsets: ["latin"],
  weight: ["400", "500", "600", "700"],
});

const mono = JetBrains_Mono({
  variable: "--font-mono",
  subsets: ["latin"],
  weight: ["400", "500", "600", "700"],
});

const SITE_URL = "https://devsweep.arwindpianist.com";
const TITLE = "devsweep - by Arwindpianist Multimedia & Consulting (ADPMC)";
const DESCRIPTION =
  "Fast parallel TUI & CLI developer artifact sweeper. Reclaim node_modules, target, .next, and caches. By Arwindpianist Multimedia & Consulting (ADPMC).";
const OG_ALT =
  "devsweep by ADPMC - reclaim 30.6 GiB of developer artifacts in 163ms parallel scan";

export const viewport: Viewport = {
  width: "device-width",
  initialScale: 1,
  themeColor: "#0D0D12",
};

export const metadata: Metadata = {
  metadataBase: new URL(SITE_URL),
  title: {
    default: TITLE,
    template: "%s · devsweep",
  },
  description: DESCRIPTION,
  applicationName: "devsweep",
  authors: [
    { name: "Arwin Kumar Sivakumar", url: SITE_URL },
    {
      name: "Arwindpianist Multimedia & Consulting (ADPMC)",
      url: SITE_URL,
    },
  ],
  creator: "Arwindpianist Multimedia & Consulting (ADPMC)",
  publisher: "Arwindpianist Multimedia & Consulting (ADPMC)",
  keywords: [
    "devsweep",
    "developer tools",
    "node_modules cleaner",
    "rust tui",
    "disk cleanup",
    "ADPMC",
  ],
  category: "developer tools",
  icons: {
    icon: [
      { url: "/favicon.svg", type: "image/svg+xml" },
      { url: "/icon.svg", type: "image/svg+xml" },
    ],
    apple: [{ url: "/apple-icon.png", sizes: "180x180", type: "image/png" }],
  },
  openGraph: {
    title: "devsweep by ADPMC",
    description:
      "Scan and clean heavy development build artifacts with a fast Rust TUI. 30.6 GiB in 163ms parallel scan.",
    url: SITE_URL,
    siteName: "devsweep",
    locale: "en_US",
    type: "website",
    images: [
      {
        url: "/og-image.png",
        width: 1200,
        height: 630,
        alt: OG_ALT,
        type: "image/png",
      },
    ],
  },
  twitter: {
    card: "summary_large_image",
    title: "devsweep by ADPMC",
    description:
      "Fast parallel TUI & CLI developer artifact sweeper from Arwindpianist Multimedia & Consulting.",
    images: [
      {
        url: "/og-image.png",
        alt: OG_ALT,
      },
    ],
  },
  alternates: {
    canonical: SITE_URL,
  },
};

export default function RootLayout({ children }: LayoutProps<"/">) {
  return (
    <html
      lang="en"
      className={`${display.variable} ${mono.variable} h-full antialiased`}
    >
      <body className="flex min-h-full max-w-[100vw] flex-col overflow-x-clip bg-bg text-text">
        {children}
      </body>
    </html>
  );
}
