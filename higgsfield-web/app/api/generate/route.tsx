import { NextResponse } from "next/server";

// This endpoint receives a generation request from the frontend
// and forwards it to the Rust backend API.
// The Rust backend runs on http://localhost:8080 by default.

export async function POST(request: Request) {
  try {
    const body = await request.json();

    // Forward to Rust backend
    const backendResponse = await fetch("http://localhost:8080/api/generate", {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
      },
      body: JSON.stringify(body),
    });

    const data = await backendResponse.json();

    if (!backendResponse.ok) {
      return NextResponse.json(
        { error: data.error || "Generation failed" },
        { status: backendResponse.status }
      );
    }

    return NextResponse.json(data);
  } catch (error) {
    return NextResponse.json(
      { error: "Failed to connect to backend" },
      { status: 500 }
    );
  }
}

// Health check
export async function GET() {
  return NextResponse.json({ status: "ok", endpoint: "/api/generate" });
}