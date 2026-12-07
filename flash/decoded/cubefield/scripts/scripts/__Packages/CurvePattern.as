class CurvePattern extends CubePattern
{
   var GenerationDistance;
   var generations;
   function CurvePattern(numGenerations, cubeSize, curveSize, width)
   {
      super(numGenerations,cubeSize);
      this.generations = new Array(numGenerations);
      var _loc7_ = 6.283185307179586 / numGenerations;
      var _loc5_ = width / 2 * cubeSize;
      var _loc3_ = 0;
      var _loc4_;
      while(_loc3_ < numGenerations)
      {
         this.generations[_loc3_] = new Array(2);
         _loc4_ = cubeSize * Math.round(curveSize * Math.sin(_loc3_ * _loc7_));
         this.generations[_loc3_][0] = _loc5_ + _loc4_;
         this.generations[_loc3_][1] = - _loc5_ + _loc4_;
         _loc3_ = _loc3_ + 1;
      }
      this.GenerationDistance = 2;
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
