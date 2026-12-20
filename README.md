# new-burvy-dev
My personal site!

# Projects
How to add a new project:
1. Go to `src/projects.rs`
2. Make a new `Project` struct in the `PROJECTS` const
3. Link it to the project, whether it be a website or a site displayed in 
`/projects/<project>`
4. Of course make a 2000x1000 picture
5. Convert the picture to a webp using 
`.\tools\webp.ps1 <png> Z:\Project\new-burvy-dev\site\images\projects`

If you're using the standard "running from wasm" setup just go to `site/projects` and copy the `life/` folder, 
rename everything inside from `Life` to whatever the new project is
