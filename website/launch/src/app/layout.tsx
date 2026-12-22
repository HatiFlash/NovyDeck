import type { Metadata, Viewport } from "next";
import localFont from "next/font/local";
import { INSTALLER, VERSION } from "../components/content";
import "./globals.css";

const novyDisplay = localFont({
  src: "../../public/fonts/InterDisplay-Bold.woff2",
  variable: "--font-novy-display",
  weight: "700",
  display: "swap",
});
const novyText = localFont({
  src: [
    { path: "../../public/fonts/Inter-Regular.woff2", weight: "400" },
    { path: "../../public/fonts/Inter-SemiBold.woff2", weight: "600" },
  ],
  variable: "--font-novy-text",
  display: "swap",
});
const basePath = process.env.NEXT_PUBLIC_SITE_BASE_PATH || "";

const SITE_URL = "https://hatiflash.github.io/NovyDeck/";
const OG_IMAGE_URL = "https://hatiflash.github.io/NovyDeck/assets/og-novydeck.png";
const SITE_TITLE = "NovyDeck — Logiciel Windows open source pour FIFINE D6 et Stream Deck (macros, profils)";
const SITE_DESCRIPTION =
  "Logiciel libre et open source pour Windows qui pilote le FIFINE AmpliGame D6 et l'Elgato Stream Deck : touches personnalisées, macros visuelles, profils, médias et plugins.";

const softwareApplicationJsonLd = {
  "@context": "https://schema.org",
  "@type": "SoftwareApplication",
  name: "NovyDeck",
  softwareVersion: VERSION,
  description: SITE_DESCRIPTION,
  operatingSystem: "Windows 10, Windows 11",
  applicationCategory: "UtilitiesApplication",
  offers: {
    "@type": "Offer",
    price: "0",
    priceCurrency: "EUR",
  },
  url: SITE_URL,
  downloadUrl: INSTALLER,
  sameAs: "https://github.com/HatiFlash/NovyDeck",
  image: OG_IMAGE_URL,
  license: "https://github.com/HatiFlash/NovyDeck/blob/main/LICENSE",
};

export const metadata: Metadata = {
  metadataBase: new URL(SITE_URL),
  title: SITE_TITLE,
  description: SITE_DESCRIPTION,
  applicationName: "NovyDeck",
  verification: {
    google: "uI96OM25N4lrFdVJ5bBMg6raeGQZFyMtcFQXWG5ciiI",
  },
  alternates: {
    canonical: SITE_URL,
  },
  openGraph: {
    title: SITE_TITLE,
    description: SITE_DESCRIPTION,
    url: SITE_URL,
    siteName: "NovyDeck",
    locale: "fr_FR",
    type: "website",
    images: [
      {
        url: OG_IMAGE_URL,
        width: 1200,
        height: 630,
        alt: "Interface de NovyDeck sur Windows avec les 15 touches du FIFINE D6",
      },
    ],
  },
  twitter: {
    card: "summary_large_image",
    title: SITE_TITLE,
    description: SITE_DESCRIPTION,
    images: [OG_IMAGE_URL],
  },
  icons: { icon: `${basePath}/assets/novydeck-logo.webp` },
};

export const viewport: Viewport = { width: "device-width", initialScale: 1, themeColor: "#1f5cff" };

export default function RootLayout({ children }: Readonly<{ children: React.ReactNode }>) {
  return (
    <html lang="fr" className={`${novyDisplay.variable} ${novyText.variable}`}>
      <body>
        <script
          type="application/ld+json"
          dangerouslySetInnerHTML={{ __html: JSON.stringify(softwareApplicationJsonLd) }}
        />
        {children}
      </body>
    </html>
  );
}
