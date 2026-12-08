onClipEvent(load){
   rsp = 0.5;
   _rotation = !_root.prevAng ? -28 : _root.prevAng;
   splaying = false;
   splaying2 = false;
   sounds = new Array(new Sound(),new Sound(),new Sound(),new Sound(),new Sound(),new Sound());
   sounds[0].attachSound("cat1");
   sounds[1].attachSound("cat2");
   sounds[2].attachSound("cat3");
   sounds[3].attachSound("cat4");
   sounds[4].attachSound("cat5");
   sounds[5].attachSound("cat6");
}
