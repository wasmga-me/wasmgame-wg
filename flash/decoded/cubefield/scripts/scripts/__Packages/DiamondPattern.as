class DiamondPattern extends CubePattern
{
   var GenerationDistance;
   var generations;
   function DiamondPattern(numGenerations, cubeSize, width, scale)
   {
      super(numGenerations,cubeSize);
      width = 6;
      this.generations = new Array(numGenerations);
      var _loc11_ = Math.floor(width / 2);
      var _loc7_ = Math.ceil(numGenerations / 2);
      var _loc12_ = 2 * scale;
      var _loc13_ = _loc11_ / scale;
      var _loc5_ = 0;
      while(_loc5_ < _loc13_)
      {
         this.generations[_loc5_] = new Array(2);
         this.generations[_loc5_][0] = (_loc11_ + _loc5_ * _loc12_) * cubeSize;
         this.generations[_loc5_][1] = - this.generations[_loc5_][0];
         _loc5_ = _loc5_ + 1;
      }
      _loc5_ = _loc13_;
      var _loc8_;
      while(_loc5_ < _loc7_)
      {
         _loc8_ = _loc5_ * _loc12_;
         this.generations[_loc5_] = new Array(4);
         this.generations[_loc5_][0] = (_loc11_ + _loc8_) * cubeSize;
         this.generations[_loc5_][1] = - this.generations[_loc5_][0];
         this.generations[_loc5_][2] = (_loc8_ - width) * cubeSize;
         this.generations[_loc5_][3] = - this.generations[_loc5_][2];
         _loc5_ = _loc5_ + 1;
      }
      var _loc10_ = 0;
      if(numGenerations % 2 == 1)
      {
         _loc10_ = 1;
      }
      _loc5_ = _loc10_;
      var _loc6_;
      var _loc4_;
      var _loc3_;
      while(_loc5_ < _loc7_)
      {
         _loc6_ = _loc7_ - 1 - _loc5_;
         _loc4_ = _loc7_ + _loc5_ - _loc10_;
         this.generations[_loc4_] = new Array(this.generations[_loc6_].length);
         _loc3_ = 0;
         while(_loc3_ < this.generations[_loc4_].length)
         {
            this.generations[_loc4_][_loc3_] = this.generations[_loc6_][_loc3_];
            _loc3_ = _loc3_ + 1;
         }
         _loc5_ = _loc5_ + 1;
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
