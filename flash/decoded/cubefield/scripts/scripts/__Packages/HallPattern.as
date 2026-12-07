class HallPattern extends CubePattern
{
   var GenerationDistance;
   var generations;
   function HallPattern(numGenerations, cubeSize, width)
   {
      super(numGenerations,cubeSize);
      var _loc4_ = cubeSize * width / 2;
      this.generations = new Array(numGenerations);
      var _loc3_ = 0;
      while(_loc3_ < numGenerations)
      {
         this.generations[_loc3_] = new Array(- _loc4_,_loc4_);
         _loc3_ = _loc3_ + 1;
      }
      this.GenerationDistance = 1.9;
   }
   function Generate(offset)
   {
      var _loc3_ = this.generations[this.currentGeneration++];
      var _loc2_ = 0;
      while(_loc2_ < _loc3_.length)
      {
         _loc3_[_loc2_] += offset;
         _loc2_ = _loc2_ + 1;
      }
      return _loc3_;
   }
}
