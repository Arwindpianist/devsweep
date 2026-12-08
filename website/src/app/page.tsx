import { Benchmarks } from "@/components/Benchmarks";
import { CaseStudies } from "@/components/CaseStudies";
import { Footer } from "@/components/Footer";
import { Hero } from "@/components/Hero";
import { Install } from "@/components/Install";
import { Nav } from "@/components/Nav";
import { Playground } from "@/components/Playground";
import { ShareLinks } from "@/components/ShareLinks";

export default function Home() {
  return (
    <div id="top" className="flex min-w-0 flex-1 flex-col overflow-x-clip">
      <Nav />
      <main className="min-w-0 overflow-x-clip">
        <Hero />
        <Playground />
        <section
          id="share"
          className="border-t border-border-soft"
        >
          <div className="mx-auto flex max-w-6xl flex-col gap-6 px-4 py-14 sm:px-5">
            <div className="max-w-2xl">
              <h2 className="text-2xl font-semibold tracking-tight text-text sm:text-3xl">
                Share <span className="text-accent">devsweep</span> if it saves
                you gigabytes
              </h2>
              <p className="mt-2 text-sm text-muted">
                Open source from Arwindpianist Multimedia &amp; Consulting
                (ADPMC). Star the repo or share the site with your team.
              </p>
            </div>
            <ShareLinks />
          </div>
        </section>
        <CaseStudies />
        <Install />
        <Benchmarks />
      </main>
      <Footer />
    </div>
  );
}
