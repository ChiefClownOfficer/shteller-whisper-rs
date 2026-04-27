import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "Shteller Whisper",
  description: "Apple-style desktop transcription client",
};

export default function RootLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  return (
    <html lang="en">
      <body className="bg-transparent">{children}</body>
    </html>
  );
}
