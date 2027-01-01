export const metadata = {
  title: "Higgsfield Alternative",
  description: "AI Creative Production Platform - text-to-image, image-to-image, and tools",
};

export default function RootLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  return (
    <html lang="en">
      <body className="bg-background text-foreground">
        {children}
      </body>
    </html>
  );
}