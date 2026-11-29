import LaunchExperience from "../components/LaunchExperience";
import { fetchGitHubStarsAtBuild } from "../components/githubStars";

export default async function Home() {
  const initialStars = await fetchGitHubStarsAtBuild();
  return <LaunchExperience initialStars={initialStars} />;
}
