import Link from "next/link";

export default function Home() {
  return (
    <div className="min-h-screen bg-gradient-to-br from-zinc-50 to-zinc-100 dark:from-zinc-900 dark:to-black">
      {/* Hero Section */}
      <div className="container mx-auto px-4 py-16">
        <div className="text-center mb-16">
          <div className="text-6xl mb-6">🛡️</div>
          <h1 className="text-5xl md:text-6xl font-bold text-zinc-900 dark:text-zinc-50 mb-4">
            ZecDev Toolkit
          </h1>
          <p className="text-xl md:text-2xl text-zinc-600 dark:text-zinc-400 mb-8 max-w-3xl mx-auto">
            A modern, visual developer toolkit that makes Zcash development as easy as Ethereum development
          </p>
          <div className="flex flex-col sm:flex-row gap-4 justify-center">
            <Link
              href="/inspector"
              className="px-8 py-4 bg-blue-600 hover:bg-blue-700 text-white font-semibold rounded-lg transition-colors shadow-lg"
            >
              Try Inspector
            </Link>
            <Link
              href="/monitor"
              className="px-8 py-4 bg-white dark:bg-zinc-800 hover:bg-zinc-100 dark:hover:bg-zinc-700 text-zinc-900 dark:text-zinc-50 font-semibold rounded-lg transition-colors shadow-lg border border-zinc-200 dark:border-zinc-700"
            >
              View Monitor
            </Link>
          </div>
        </div>

        {/* Features Grid */}
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-6 mb-16">
          <FeatureCard
            icon="🔍"
            title="Transaction Inspector"
            description="Decode and visualize shielded transactions with detailed breakdowns"
            href="/inspector"
          />
          <FeatureCard
            icon="📊"
            title="Network Monitor"
            description="Real-time view of your local Zcash network activity and stats"
            href="/monitor"
          />
          <FeatureCard
            icon="📇"
            title="Address Book"
            description="Manage and label test addresses for easy organization"
            href="/addresses"
          />
          <FeatureCard
            icon="📜"
            title="Transaction History"
            description="View and search your complete transaction history"
            href="/history"
          />
        </div>

        {/* Quick Start */}
        <div className="bg-white dark:bg-zinc-800 rounded-lg shadow-xl p-8 mb-16">
          <h2 className="text-3xl font-bold text-zinc-900 dark:text-zinc-50 mb-6">
            Quick Start
          </h2>
          <div className="grid grid-cols-1 md:grid-cols-3 gap-6">
            <Step
              number="1"
              title="Initialize"
              command="zecdev init"
              description="Set up your local Zcash development environment"
            />
            <Step
              number="2"
              title="Start Network"
              command="zecdev start"
              description="Launch your local Zcash testnet"
            />
            <Step
              number="3"
              title="Explore"
              command="zecdev ui"
              description="Open the web interface and start building"
            />
          </div>
        </div>

        {/* Why ZecDev */}
        <div className="bg-gradient-to-r from-purple-600 to-blue-600 rounded-lg shadow-xl p-8 text-white">
          <h2 className="text-3xl font-bold mb-6">Why ZecDev Toolkit?</h2>
          <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
            <Benefit
              title="One-Command Setup"
              description="No manual node configuration. Get started in under 5 minutes."
            />
            <Benefit
              title="Visual Tools"
              description="Understand shielded transactions through intuitive visualizations."
            />
            <Benefit
              title="Unified Interface"
              description="Everything you need in one cohesive toolkit."
            />
            <Benefit
              title="Developer-Friendly"
              description="Clear documentation and examples to accelerate development."
            />
          </div>
        </div>
      </div>
    </div>
  );
}

function FeatureCard({ icon, title, description, href }: { icon: string; title: string; description: string; href: string }) {
  return (
    <Link
      href={href}
      className="bg-white dark:bg-zinc-800 rounded-lg shadow-lg p-6 hover:shadow-xl transition-shadow border border-zinc-200 dark:border-zinc-700"
    >
      <div className="text-4xl mb-4">{icon}</div>
      <h3 className="text-xl font-semibold text-zinc-900 dark:text-zinc-50 mb-2">
        {title}
      </h3>
      <p className="text-zinc-600 dark:text-zinc-400 text-sm">
        {description}
      </p>
    </Link>
  );
}

function Step({ number, title, command, description }: { number: string; title: string; command: string; description: string }) {
  return (
    <div className="relative">
      <div className="bg-blue-100 dark:bg-blue-900 text-blue-700 dark:text-blue-300 w-10 h-10 rounded-full flex items-center justify-center font-bold text-lg mb-4">
        {number}
      </div>
      <h3 className="text-xl font-semibold text-zinc-900 dark:text-zinc-50 mb-2">
        {title}
      </h3>
      <code className="block bg-zinc-100 dark:bg-zinc-900 text-zinc-900 dark:text-zinc-50 px-3 py-2 rounded font-mono text-sm mb-2">
        {command}
      </code>
      <p className="text-zinc-600 dark:text-zinc-400 text-sm">
        {description}
      </p>
    </div>
  );
}

function Benefit({ title, description }: { title: string; description: string }) {
  return (
    <div className="flex gap-3">
      <div className="flex-shrink-0">
        <svg className="w-6 h-6 text-white" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M5 13l4 4L19 7" />
        </svg>
      </div>
      <div>
        <h3 className="font-semibold mb-1">{title}</h3>
        <p className="text-blue-100 text-sm">{description}</p>
      </div>
    </div>
  );
}
