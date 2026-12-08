class org.aswing.util.ArrayUtils
{
   function ArrayUtils()
   {
   }
   static function §each§(arr, operation)
   {
      var _loc1_ = 0;
      while(_loc1_ < arr.length)
      {
         operation(arr[_loc1_]);
         _loc1_ = _loc1_ + 1;
      }
   }
   static function setSize(arr, size)
   {
      if(size < 0)
      {
         size = 0;
      }
      if(size == arr.length)
      {
         return undefined;
      }
      if(size > arr.length)
      {
         arr[size - 1] = undefined;
      }
      else
      {
         arr.splice(size);
      }
   }
   static function removeFromArray(arr, obj)
   {
      var _loc1_ = 0;
      while(_loc1_ < arr.length)
      {
         if(arr[_loc1_] == obj)
         {
            arr.splice(_loc1_,1);
            return _loc1_;
         }
         _loc1_ = _loc1_ + 1;
      }
      return -1;
   }
   static function removeAllFromArray(arr, obj)
   {
      var _loc1_ = 0;
      while(_loc1_ < arr.length)
      {
         if(arr[_loc1_] == obj)
         {
            arr.splice(_loc1_,1);
            _loc1_ = _loc1_ - 1;
         }
         _loc1_ = _loc1_ + 1;
      }
   }
   static function removeAllBehindSomeIndex(array, index)
   {
      if(index <= 0)
      {
         array.splice(0,array.length);
         return undefined;
      }
      var _loc3_ = array.length;
      var _loc1_ = index + 1;
      while(_loc1_ < _loc3_)
      {
         array.pop();
         _loc1_ = _loc1_ + 1;
      }
   }
   static function indexInArray(arr, obj)
   {
      var _loc1_ = 0;
      while(_loc1_ < arr.length)
      {
         if(arr[_loc1_] == obj)
         {
            return _loc1_;
         }
         _loc1_ = _loc1_ + 1;
      }
      return -1;
   }
   static function cloneArray(arr)
   {
      return arr.concat();
   }
}
