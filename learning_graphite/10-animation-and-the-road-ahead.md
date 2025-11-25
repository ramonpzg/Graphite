
# Part 10: Animation & The Road Ahead

Welcome to the final part of our journey. We've covered an immense amount of ground, from the basics of Rust to the intricacies of the Graphite node graph. You've even made your first contribution to the project. For our grand finale, we're going to do something fun: we're going to bring our pentagon to life with a simple animation.

## The Illusion of Movement

Animation in computer graphics is an illusion. It's created by displaying a series of still images, or "frames," in rapid succession. Each frame is slightly different from the last, creating the perception of movement.

To create an animation in Graphite, we need two things:

1.  **State**: We need a way to store the current state of our animation. For example, if we're making our pentagon pulse with color, our state might be the current color.
2.  **An Event Loop**: We need a way to update the state for each frame and then re-render the scene. This is typically done with an event loop, which is a loop that runs continuously, processing events (like user input or a timer) and updating the application accordingly.

## Animating the Pentagon

Let's create a simple animation that makes our pentagon's color pulse. The key to this is the `time` node, which provides the current time in seconds as an input to the node graph. We can use this to drive our animation.

Here's how we can modify our node graph from Part 4 to animate the color of our pentagon.

1.  **Add a `Time` Node**: First, we need a `Time` node to get the current time.
2.  **Use a `Sine` Node**: We'll pipe the output of the `Time` node into a `Sine` node. This will give us a value that oscillates smoothly between -1 and 1.
3.  **Map the Sine Wave to a Color**: We'll then need to map the output of the `Sine` node to a color. We can do this with a bit of math to shift and scale the sine wave to a pleasant color range.
4.  **Connect to the Pentagon**: Finally, we'll connect the output of our color logic to the color input of our `PentagonNode`.

Building this graph programmatically is a bit complex for a tutorial, but it's a great exercise to try on your own. For now, it's enough to understand the concept: we're using the time as an input to drive a change in a property of our shape.

## The Road Ahead

And with that, our 10-part journey comes to an end. But your journey with Rust and Graphite is just beginning. You've built a solid foundation, and you're now well-equipped to explore the rest of the codebase and contribute to the project.

Here are a few ideas for what you can do next:

*   **Tackle a "Good First Issue"**: The Graphite issue tracker on GitHub has a label for "good first issues." These are issues that the maintainers have identified as being a good entry point for new contributors.
*   **Implement the Pentagon Tool UI**: In Part 9, we created the backend for the pentagon tool. A great next step would be to implement the frontend for it.
*   **Explore the Jupyter Kernel Idea**: The idea of creating a Jupyter kernel for Graphite's node graph is a fantastic one. It would be a challenging but incredibly rewarding project. You would need to learn about the Jupyter messaging protocol and how to create a custom kernel, but the payoff would be a powerful new way to interact with Graphite.

You've come a long way in a short time. You've learned a new language, explored a complex codebase, and made your first contribution. The world of open-source software is now open to you. Go forth and build amazing things.
