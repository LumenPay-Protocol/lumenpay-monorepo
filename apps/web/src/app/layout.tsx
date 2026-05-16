import type { Metadata } from "next";

export const metadata: Metadata = {
  title: "LumenPay",
  description: "Stellar-powered payments",
};

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html lang="en">
      <body>{children}</body>
    </html>
  );
}
