class IntakePattern extends CubePattern
{
   var GenerationDistance;
   var generations;
   var innerCoeff = 300;
   var innerOffset = 10;
   function IntakePattern(numGenerations, cubeSize, widthIn, widthOut)
   {
      super(numGenerations,cubeSize);
      this.GenerationDistance = 2;
      this.generations = new Array(numGenerations);
      var _loc9_ = (widthIn - widthOut / 2) / Math.log(this.innerCoeff * this.generations.length + this.innerOffset);
      var _loc7_ = widthIn;
      var _loc4_ = 0;
      var _loc6_;
      var _loc5_;
      var _loc3_;
      while(_loc4_ < this.generations.length)
      {
         _loc6_ = Math.floor(widthIn - _loc9_ * Math.log(this.innerCoeff * _loc4_ + this.innerOffset));
         _loc5_ = _loc7_ - _loc6_ + 1;
         this.generations[_loc4_] = new Array(2 * _loc5_);
         _loc3_ = 0;
         while(_loc3_ < _loc5_)
         {
            this.generations[_loc4_][_loc3_] = (_loc6_ + _loc3_) * cubeSize;
            this.generations[_loc4_][_loc3_ + _loc5_] = - this.generations[_loc4_][_loc3_];
            _loc3_ = _loc3_ + 1;
         }
         _loc7_ = _loc6_;
         _loc4_ = _loc4_ + 1;
      }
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
