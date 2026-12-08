if(!_root.control.rshata())
{
   if(_root.control.rsir() && _root.control.rrkv3())
   {
      stop();
   }
   else if(!_root.control.rsir() && _root.control.rlkv3())
   {
      stop();
   }
}
else if(_root.control.rshata())
{
   if(_root.control.rsir() && _root.control.rlkv3())
   {
      stop();
   }
   else if(!_root.control.rsir() && _root.control.rrkv3())
   {
      stop();
   }
}
