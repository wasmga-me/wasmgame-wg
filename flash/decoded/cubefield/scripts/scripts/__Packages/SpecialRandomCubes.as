class SpecialRandomCubes extends CubePattern
{
   var ClearOffset;
   var GenerationDistance;
   var cubeSize;
   var currentGeneration;
   var density;
   var generationWidth;
   var halfGenerationWidth;
   var maxGen;
   var minGen;
   function SpecialRandomCubes(numGenerations, cubeSize, generationWidth, generationDistance, density, minGen, maxGen)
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
      var _loc6_ = offset % this.cubeSize;
      var _loc4_;
      while((_loc3_.Elements < this.minGen || Math.random() < this.density) && _loc3_.Elements <= this.maxGen)
      {
         _loc4_ = (2 + Math.round(Math.random() * this.halfGenerationWidth)) * this.cubeSize;
         if(Math.random() < 0.5)
         {
            _loc4_ *= -1;
         }
         _loc3_.Enqueue(_loc4_ - _loc6_);
      }
      var _loc5_ = new Array(_loc3_.Elements);
      var _loc2_ = 0;
      while(_loc2_ < _loc5_.length)
      {
         _loc5_[_loc2_] = _loc3_.Dequeue();
         _loc2_ = _loc2_ + 1;
      }
      return _loc5_;
   }
}
