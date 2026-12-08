class CubePattern
{
   var GenerationDistance;
   var cubeSize;
   var numGenerations;
   var currentGeneration = 0;
   var ClearOffset = false;
   function CubePattern(numGenerations, cubeSize)
   {
      this.numGenerations = numGenerations;
      this.cubeSize = cubeSize;
      this.GenerationDistance = 1;
   }
   function Done()
   {
      return this.currentGeneration >= this.numGenerations;
   }
   function Generate(offset)
   {
      return null;
   }
}
