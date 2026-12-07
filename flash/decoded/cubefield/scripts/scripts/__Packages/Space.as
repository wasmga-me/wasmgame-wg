class Space extends CubePattern
{
   var ClearOffset;
   var currentGeneration;
   function Space(numGenerations, cubeSize)
   {
      super(numGenerations,cubeSize);
      this.ClearOffset = true;
   }
   function Generate()
   {
      this.currentGeneration++;
      return new Array(0);
   }
}
