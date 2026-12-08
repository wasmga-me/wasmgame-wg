class RandomCubes extends CubePattern
{
   var GenerationDistance;
   var cubeSize;
   var density;
   var generationWidth;
   var halfGenerationWidth;
   var maxGen;
   var minGen;
   function RandomCubes(numGenerations, cubeSize, generationWidth, generationDistance, density, minGen, maxGen)
   {
      super(numGenerations,cubeSize);
      this.density = density;
      this.generationWidth = generationWidth;
      this.halfGenerationWidth = Math.round(generationWidth / 2);
      this.minGen = minGen;
      this.maxGen = maxGen;
      this.GenerationDistance = generationDistance;
      this.ClearOffset = true;
   }
   function Generate(offset)
   {
      this.currentGeneration++;
      var _loc3_ = new Queue();
      var _loc5_ = offset % this.cubeSize;
      while((_loc3_.Elements < this.minGen || Math.random() < this.density) && _loc3_.Elements <= this.maxGen)
      {
         _loc3_.Enqueue((Math.round(Math.random() * this.generationWidth) - this.halfGenerationWidth) * this.cubeSize - _loc5_);
      }
      var _loc4_ = new Array(_loc3_.Elements);
      var _loc2_ = 0;
      while(_loc2_ < _loc4_.length)
      {
         _loc4_[_loc2_] = _loc3_.Dequeue();
         _loc2_ = _loc2_ + 1;
      }
      return _loc4_;
   }
}
