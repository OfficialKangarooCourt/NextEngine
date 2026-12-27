# Next Engine

Next Engine is a game engine that aims to be performant and efficient while allowing game developers the flexibility to create any game they can dream up.

Next Engine is NOT production ready. It is still in development and is subject to undergo breaking changes at any time.

## AI Usage

Kangaroo Court remains firmly against the use of Artificial Intelligence in the arts, and we consider game development an art just like all the others. Art is meant to share the human experience, and that is not something we believe a machine can replicate no matter how advanced it is. Because of this, Next Engine will not be developed by AI in any form and contributors are expected to adhere to this. More information for contributors can be found in the contribution section of this README.

The Terms of Use for this engine also specifies that no AI generated content may be published using this engine. Maintainers of this engine reserve the right to submit takedown requests for any games found to be breaking these rules.

## How Does It Work?

Next Engine is different to other industry standard game engines like Unreal Engine and Unity because it is built on top of an Entity-Component-System (ECS) core. We aren't going to explain what that is here, but it provides a few benefits at the cost of a slightly bigger learning curve to get started. Next Engine aims to ease this curve by providing an editor interface that is familiar and hides most of the ECS implementation behind it.

Next Engine is also built with modularity in mind. The key focus is this: if a feature isn't used in a game, it isn't included in the runtime. This cleans up the bloat that comes with most other engine runtimes. If you're building a 2d game, why even compile 3d aspects of the engine?

Next Engine games essentially boil down to a single Rust project that will compile natively to whatever platform the game is being packaged for.

## Why Rust?

Yes, we know. It feels like everything is being rewritten in Rust recently. But we have a few good reasons why we decided to go with Rust for Next Engine:

- Stability is a key priority, and Rust makes this much easier than alternatives like C and C++

## Contributing

Next Engine welcomes contributors! Contributors are expected to follow the contribution guide (COMING SOON).

To contribute, follow these steps:

1. Fork the engine
2. Create a new branch describing the changes you are making (ie. feature/voxel_module, fix/2d_crash, clean/2d_module, doc/graphics, optimize/3d_lights, etc)
3. Commit changes using short but descriptive commit messages following the [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/#specification) specification
4. Create a pull request with a short title and a summary that describes the changes you made, why you made them, and how you tested them
5. Make and requested changes and answer and questions maintainers have regarding your pull request